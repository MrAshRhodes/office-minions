---
phase: 7
slug: sprite-redesign
status: draft
nyquist_compliant: false
wave_0_complete: false
created: 2026-03-14
---

# Phase 7 — Validation Strategy

> Per-phase validation contract for feedback sampling during execution.

---

## Test Infrastructure

| Property | Value |
|----------|-------|
| **Framework** | Rust built-in (`cargo test`) |
| **Config file** | none (uses Cargo.toml test discovery) |
| **Quick run command** | `cargo build 2>&1` |
| **Full suite command** | `cargo test 2>&1` |
| **Estimated runtime** | ~15 seconds |

---

## Sampling Rate

- **After every task commit:** Run `cargo build 2>&1`
- **After every plan wave:** Run `cargo test 2>&1`
- **Before `/gsd:verify-work`:** Full suite must be green
- **Max feedback latency:** 15 seconds

---

## Per-Task Verification Map

| Task ID | Plan | Wave | Requirement | Test Type | Automated Command | File Exists | Status |
|---------|------|------|-------------|-----------|-------------------|-------------|--------|
| 07-01-01 | 01 | 0 | SPRITE-02 | unit | `cargo test sprite_outline_not_empty` | ❌ W0 | ⬜ pending |
| 07-01-02 | 01 | 0 | SPRITE-03 | unit | `cargo test sprites_poses_distinct` | ❌ W0 | ⬜ pending |
| 07-01-03 | 01 | 0 | SPRITE-04 | unit | `cargo test blink_macro_eye_positions` | ❌ W0 | ⬜ pending |
| 07-01-04 | 01 | 0 | SPRITE-05 | unit | `cargo test walk_sprite_dimensions` | ❌ W0 | ⬜ pending |
| 07-01-05 | 01 | 0 | SPRITE-06 | unit | `cargo test layout_constants_7x7` | ❌ W0 | ⬜ pending |
| 07-01-06 | 01 | 0 | SPRITE-07 | unit | `cargo test easter_egg_pool_bounds` | ❌ W0 | ⬜ pending |
| 07-02-01 | 02 | 1 | SPRITE-01 | compile | `cargo build` | ✅ sprites.rs | ⬜ pending |
| 07-02-02 | 02 | 1 | SPRITE-06 | unit | `cargo test layout_constants_7x7` | ❌ W0 | ⬜ pending |
| 07-03-01 | 03 | 1 | SPRITE-01, SPRITE-02 | unit | `cargo test sprite_outline_not_empty` | ❌ W0 | ⬜ pending |
| 07-03-02 | 03 | 1 | SPRITE-03 | unit | `cargo test sprites_poses_distinct` | ❌ W0 | ⬜ pending |
| 07-03-03 | 03 | 1 | SPRITE-04 | unit | `cargo test blink_macro_eye_positions` | ❌ W0 | ⬜ pending |
| 07-03-04 | 03 | 1 | SPRITE-05 | unit | `cargo test walk_sprite_dimensions` | ❌ W0 | ⬜ pending |
| 07-04-01 | 04 | 2 | SPRITE-07 | unit | `cargo test easter_egg_pool_bounds` | ❌ W0 | ⬜ pending |
| 07-05-01 | 05 | 2 | SPRITE-06 | integration | `cargo test 2>&1` | ✅ existing | ⬜ pending |

*Status: ⬜ pending · ✅ green · ❌ red · ⚠️ flaky*

---

## Wave 0 Requirements

- [ ] `src/render/sprites.rs` — test module with stubs for: `sprite_outline_not_empty`, `sprites_poses_distinct`, `blink_macro_eye_positions`, `walk_sprite_dimensions`
- [ ] `src/render/office.rs` — test module with stub for: `layout_constants_7x7`
- [ ] `src/app.rs` — test module with stub for: `easter_egg_pool_bounds`
- [ ] Framework install: none needed — `cargo test` is built-in

*Existing infrastructure covers test execution; only test stubs need creation.*

---

## Manual-Only Verifications

| Behavior | Requirement | Why Manual | Test Instructions |
|----------|-------------|------------|-------------------|
| Silhouettes recognizable without colour | SPRITE-02 | Subjective visual assessment | Run app, visually verify each persona outline is distinct when viewed with `--no-color` flag or by squinting |
| Easter egg sprites recognizable | SPRITE-07 | Subjective visual assessment | Run app, trigger Easter egg (set seed), verify characters are identifiable |
| Fade-in/out animations work at 7x7 | SPRITE-06 | Runtime visual rendering | Run app, trigger agent transitions, observe animation smoothness |

---

## Validation Sign-Off

- [ ] All tasks have `<automated>` verify or Wave 0 dependencies
- [ ] Sampling continuity: no 3 consecutive tasks without automated verify
- [ ] Wave 0 covers all MISSING references
- [ ] No watch-mode flags
- [ ] Feedback latency < 15s
- [ ] `nyquist_compliant: true` set in frontmatter

**Approval:** pending
