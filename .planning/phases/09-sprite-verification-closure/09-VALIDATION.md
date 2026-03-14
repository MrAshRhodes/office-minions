---
phase: 09
slug: sprite-verification-closure
status: draft
nyquist_compliant: false
wave_0_complete: false
created: 2026-03-14
---

# Phase 09 — Validation Strategy

> Per-phase validation contract for feedback sampling during execution.

---

## Test Infrastructure

| Property | Value |
|----------|-------|
| **Framework** | Rust built-in (`cargo test`) plus manual terminal verification |
| **Config file** | none (uses Cargo.toml test discovery) |
| **Quick run command** | `cargo build 2>&1` |
| **Full suite command** | `cargo test --test render_tests --test app_tests --test agent_lifecycle_tests 2>&1` |
| **Estimated runtime** | ~20 seconds |

---

## Sampling Rate

- **After every task commit:** Run `cargo build 2>&1`
- **After every plan wave:** Run `cargo test --test render_tests --test app_tests --test agent_lifecycle_tests 2>&1`
- **Before `$gsd-verify-work`:** Full targeted suite must be green
- **Max feedback latency:** 20 seconds

---

## Per-Task Verification Map

| Task ID | Plan | Wave | Requirement | Test Type | Automated Command | File Exists | Status |
|---------|------|------|-------------|-----------|-------------------|-------------|--------|
| 09-01-01 | 01 | 0 | SPRITE-01, SPRITE-03, SPRITE-04, SPRITE-05, SPRITE-07 | compile + targeted unit | `cargo build && cargo test sprite 2>&1` | ✅ existing | ⬜ pending |
| 09-01-02 | 01 | 0 | SPRITE-06 | targeted render | `cargo test --test render_tests 2>&1` | ✅ existing | ⬜ pending |
| 09-01-03 | 01 | 0 | SPRITE-01, SPRITE-02, SPRITE-03, SPRITE-04, SPRITE-05, SPRITE-06, SPRITE-07 | traceability audit | `rg -n "SPRITE-0|requirements-completed|walk_sprite|blink|easter" .planning/phases/07-sprite-redesign src tests` | ✅ existing | ⬜ pending |
| 09-02-01 | 02 | 1 | SPRITE-02, SPRITE-06, SPRITE-07 | manual | `cargo run -- --debug --no-splash` | ✅ existing | ⬜ pending |
| 09-02-02 | 02 | 1 | SPRITE-01, SPRITE-02, SPRITE-03, SPRITE-04, SPRITE-05, SPRITE-06, SPRITE-07 | targeted regression | `cargo test --test render_tests --test app_tests --test agent_lifecycle_tests 2>&1` | ✅ existing | ⬜ pending |

*Status: ⬜ pending · ✅ green · ❌ red · ⚠️ flaky*

---

## Wave 0 Requirements

- [ ] Existing infrastructure covers this phase; no new framework installation is needed
- [ ] Confirm the focused sprite/render/app tests still prove the cited requirements before relying on them in `07-VERIFICATION.md`
- [ ] Add narrow missing tests only if the evidence audit finds a real proof gap

---

## Manual-Only Verifications

| Behavior | Requirement | Why Manual | Test Instructions |
|----------|-------------|------------|-------------------|
| Silhouettes remain distinct without relying only on colour | SPRITE-02 | Visual readability is subjective | Run `cargo run -- --debug --no-splash`, inspect multiple regular personas, and confirm their outlines/accessories remain distinguishable in terminal rendering |
| 7x7 layout, tint, fade, and bubble alignment still read correctly | SPRITE-06 | Runtime composition and readability are best judged in the live office scene | Watch activity transitions and confirm no clipping, detached bubbles, or palette-flattening regressions |
| Easter egg sprites are recognizable as hidden-delight characters | SPRITE-07 | Recognizability is subjective at 7x7 scale | Trigger / observe Easter egg personas in debug mode and confirm they are identifiable as intentional references rather than malformed noise |

---

## Validation Sign-Off

- [ ] All tasks have `<automated>` verify or clear manual-gate justification
- [ ] Sampling continuity: no 3 consecutive tasks without automated verify
- [ ] Wave 0 covers all missing references
- [ ] No watch-mode flags
- [ ] Feedback latency < 20s
- [ ] `nyquist_compliant: true` set in frontmatter

**Approval:** pending
