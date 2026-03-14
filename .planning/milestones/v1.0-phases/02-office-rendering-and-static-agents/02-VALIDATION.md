---
phase: 2
slug: office-rendering-and-static-agents
status: draft
nyquist_compliant: false
wave_0_complete: false
created: 2026-03-12
---

# Phase 2 — Validation Strategy

> Per-phase validation contract for feedback sampling during execution.

---

## Test Infrastructure

| Property | Value |
|----------|-------|
| **Framework** | Rust built-in `#[test]` (cargo test) |
| **Config file** | none — cargo discovers tests in `tests/` automatically |
| **Quick run command** | `cargo test` |
| **Full suite command** | `cargo test -- --include-ignored` |
| **Estimated runtime** | ~5 seconds |

---

## Sampling Rate

- **After every task commit:** Run `cargo test`
- **After every plan wave:** Run `cargo test -- --include-ignored`
- **Before `/gsd:verify-work`:** Full suite must be green
- **Max feedback latency:** 5 seconds

---

## Per-Task Verification Map

| Task ID | Plan | Wave | Requirement | Test Type | Automated Command | File Exists | Status |
|---------|------|------|-------------|-----------|-------------------|-------------|--------|
| 02-01-01 | 01 | 1 | OFFICE-01 | unit | `cargo test test_furniture_renders` | ❌ W0 | ⬜ pending |
| 02-01-02 | 01 | 1 | OFFICE-01 | unit | `cargo test test_desk_colors` | ❌ W0 | ⬜ pending |
| 02-02-01 | 02 | 1 | AGENT-02 | unit | `cargo test test_sprite_position` | ❌ W0 | ⬜ pending |
| 02-02-02 | 02 | 1 | AGENT-02 | unit | `cargo test test_sprite_5x5_coverage` | ❌ W0 | ⬜ pending |
| 02-03-01 | 03 | 1 | AGENT-03 | unit | `cargo test test_label_truncation` | ❌ W0 | ⬜ pending |
| 02-03-02 | 03 | 1 | AGENT-03 | unit | `cargo test test_label_position` | ❌ W0 | ⬜ pending |
| 02-04-01 | 04 | 1 | AGENT-04 | unit | `cargo test test_status_tint_working` | ❌ W0 | ⬜ pending |
| 02-04-02 | 04 | 1 | AGENT-04 | unit | `cargo test test_status_tint_idle` | ❌ W0 | ⬜ pending |
| 02-04-03 | 04 | 1 | AGENT-04 | unit | `cargo test test_status_tint_error` | ❌ W0 | ⬜ pending |
| 02-05-01 | 05 | 1 | AGENT-06 | unit | `cargo test test_persona_range` | ❌ W0 | ⬜ pending |
| 02-05-02 | 05 | 1 | AGENT-06 | unit | `cargo test test_persona_stable` | ❌ W0 | ⬜ pending |
| 02-05-03 | 05 | 1 | AGENT-06 | unit | `cargo test test_persona_coverage` | ❌ W0 | ⬜ pending |
| 02-06-01 | 06 | 1 | TUI-02 | unit | `cargo test test_status_bar_quit_hint` | ❌ W0 | ⬜ pending |
| 02-06-02 | 06 | 1 | TUI-02 | unit | `cargo test test_status_bar_working_color` | ❌ W0 | ⬜ pending |
| 02-06-03 | 06 | 1 | TUI-02 | unit | `cargo test test_status_bar_overflow` | ❌ W0 | ⬜ pending |

*Status: ⬜ pending · ✅ green · ❌ red · ⚠️ flaky*

---

## Wave 0 Requirements

- [ ] `tests/render_tests.rs` — extend with furniture, sprite, and status bar tests (file exists from Phase 1; add new test functions)
- [ ] `src/render/sprites.rs` — new file; test coverage via render_tests.rs integration tests
- [ ] `src/app.rs` — AgentState struct and AgentStatus enum (add to existing file; covered by new tests)

*(Existing `tests/render_tests.rs` and `tests/app_tests.rs` from Phase 1 remain valid. Wave 0 work is additive.)*

---

## Manual-Only Verifications

| Behavior | Requirement | Why Manual | Test Instructions |
|----------|-------------|------------|-------------------|
| Half-block characters render correctly across terminals | AGENT-02 | Terminal rendering fidelity varies | Run `cargo run` in iTerm2 and macOS Terminal; visually confirm sprites are recognizable |
| Status tint visually distinguishable | AGENT-04 | Color perception is subjective | Cycle agents through all 4 states; confirm each color is distinct at a glance |
| Office looks like an office with recognizable furniture | OFFICE-01 | Aesthetic judgment | Run app at 80x24 and larger; confirm desks, walls, and decorations read correctly |

---

## Validation Sign-Off

- [ ] All tasks have `<automated>` verify or Wave 0 dependencies
- [ ] Sampling continuity: no 3 consecutive tasks without automated verify
- [ ] Wave 0 covers all MISSING references
- [ ] No watch-mode flags
- [ ] Feedback latency < 5s
- [ ] `nyquist_compliant: true` set in frontmatter

**Approval:** pending
