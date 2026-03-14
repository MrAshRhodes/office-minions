---
phase: 8
slug: walking-animations
status: draft
nyquist_compliant: false
wave_0_complete: false
created: 2026-03-14
---

# Phase 8 — Validation Strategy

> Per-phase validation contract for feedback sampling during execution.

---

## Test Infrastructure

| Property | Value |
|----------|-------|
| **Framework** | Rust built-in (`cargo test`) |
| **Config file** | none beyond Cargo test discovery |
| **Quick run command** | `cargo test --test app_tests --test render_tests 2>&1` |
| **Full suite command** | `cargo test 2>&1` |
| **Estimated runtime** | ~20 seconds |

---

## Sampling Rate

- **After every task commit:** Run `cargo test --test app_tests --test render_tests 2>&1`
- **After every plan wave:** Run `cargo test 2>&1`
- **Before `/gsd:verify-work`:** Full suite must be green
- **Max feedback latency:** 20 seconds

---

## Per-Task Verification Map

| Task ID | Plan | Wave | Requirement | Test Type | Automated Command | File Exists | Status |
|---------|------|------|-------------|-----------|-------------------|-------------|--------|
| 08-01-01 | 01 | 0 | WALK-03 | unit | `cargo test office_map_blocks_furniture_cells` | ❌ W0 | ⬜ pending |
| 08-01-02 | 01 | 0 | WALK-03 | unit | `cargo test office_map_anchors_walkable` | ❌ W0 | ⬜ pending |
| 08-01-03 | 01 | 0 | WALK-02 | unit | `cargo test office_map_neighbors_cardinal_only` | ❌ W0 | ⬜ pending |
| 08-02-01 | 02 | 1 | WALK-01 | integration | `cargo test --test agent_lifecycle_tests walking_route_created_on_state_change` | ❌ W0 | ⬜ pending |
| 08-02-02 | 02 | 1 | WALK-01 | integration | `cargo test --test agent_lifecycle_tests walking_reroute_after_stability_window` | ❌ W0 | ⬜ pending |
| 08-02-03 | 02 | 1 | WALK-02 | integration | `cargo test --test app_tests walking_advances_every_three_ticks` | ❌ W0 | ⬜ pending |
| 08-02-04 | 02 | 1 | WALK-05 | integration | `cargo test --test app_tests blink_resumes_after_walk_completion` | ❌ W0 | ⬜ pending |
| 08-03-01 | 03 | 2 | WALK-04 | render | `cargo test --test render_tests moving_agent_renders_at_walk_anchor` | ❌ W0 | ⬜ pending |
| 08-03-02 | 03 | 2 | WALK-04 | render | `cargo test --test render_tests moving_bubble_and_label_follow_anchor` | ❌ W0 | ⬜ pending |
| 08-03-03 | 03 | 2 | WALK-05 | render | `cargo test --test render_tests walking_uses_walk_sprite_and_no_blink` | ❌ W0 | ⬜ pending |
| 08-03-04 | 03 | 2 | WALK-04 | integration | `cargo test --test agent_lifecycle_tests fade_out_from_walk_position` | ❌ W0 | ⬜ pending |

*Status: ⬜ pending · ✅ green · ❌ red · ⚠️ flaky*

---

## Wave 0 Requirements

- [ ] `src/render/office.rs` or `src/render/office_map.rs` — add pure layout/map tests for blockers, anchors, and cardinal neighbors
- [ ] `tests/agent_lifecycle_tests.rs` — add route creation, reroute stability, and fade-while-walking coverage
- [ ] `tests/app_tests.rs` — add cadence and blink-resume assertions
- [ ] `tests/render_tests.rs` — add moving-anchor sprite / label / bubble assertions

*Existing infrastructure covers execution; Phase 8 needs targeted tests, not a new framework.*

---

## Manual-Only Verifications

| Behavior | Requirement | Why Manual | Test Instructions |
|----------|-------------|------------|-------------------|
| Movement readability at 10 Hz | WALK-02 | Smoothness/readability is subjective in a terminal | Run `cargo run -- --debug --no-splash` and observe multiple transitions between desk and work pads |
| Bubble and label attachment during motion | WALK-04 | Requires visual confirmation of overlap/clamping | Trigger active bubbles while an agent is moving and confirm they stay attached and remain inside bounds |
| Shared activity-pad clarity | WALK-01 | Best judged by scene readability, not only assertions | Watch several agents move into the center and confirm the office remains readable |

---

## Validation Sign-Off

- [ ] All tasks have `<automated>` verify or Wave 0 dependencies
- [ ] Sampling continuity: no 3 consecutive tasks without automated verify
- [ ] Wave 0 covers all MISSING references
- [ ] No watch-mode flags
- [ ] Feedback latency < 20s
- [ ] `nyquist_compliant: true` set in frontmatter

**Approval:** pending
