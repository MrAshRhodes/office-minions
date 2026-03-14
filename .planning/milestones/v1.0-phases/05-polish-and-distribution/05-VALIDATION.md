---
phase: 5
slug: polish-and-distribution
status: draft
nyquist_compliant: false
wave_0_complete: false
created: 2026-03-13
---

# Phase 5 — Validation Strategy

> Per-phase validation contract for feedback sampling during execution.

---

## Test Infrastructure

| Property | Value |
|----------|-------|
| **Framework** | Rust built-in test harness (cargo test) |
| **Config file** | none (standard `tests/` integration tests + `#[test]` unit tests) |
| **Quick run command** | `cargo test` |
| **Full suite command** | `cargo test --all` |
| **Estimated runtime** | ~15 seconds |

---

## Sampling Rate

- **After every task commit:** Run `cargo test`
- **After every plan wave:** Run `cargo test --all`
- **Before `/gsd:verify-work`:** Full suite must be green
- **Max feedback latency:** 15 seconds

---

## Per-Task Verification Map

| Task ID | Plan | Wave | Requirement | Test Type | Automated Command | File Exists | Status |
|---------|------|------|-------------|-----------|-------------------|-------------|--------|
| 05-01-01 | 01 | 1 | DIST-03 | unit | `cargo test -- cli_help` | ❌ W0 | ⬜ pending |
| 05-01-02 | 01 | 1 | DIST-03 | unit | `cargo test -- cli_watch_dir` | ❌ W0 | ⬜ pending |
| 05-01-03 | 01 | 1 | DIST-03 | unit | `cargo test -- cli_max_agents` | ❌ W0 | ⬜ pending |
| 05-01-04 | 01 | 1 | DIST-03 | unit | `cargo test -- cli_no_splash` | ❌ W0 | ⬜ pending |
| 05-01-05 | 01 | 1 | — | unit | `cargo test -- fade_in_progress` | ❌ W0 | ⬜ pending |
| 05-01-06 | 01 | 1 | — | unit | `cargo test -- fade_out_removal` | ❌ W0 | ⬜ pending |
| 05-02-01 | 02 | 2 | DIST-01 | smoke | `cargo build --release && ./target/release/office-minions --help` | ✅ (via build) | ⬜ pending |
| 05-02-02 | 02 | 2 | DIST-02 | cross-platform | `cargo build --release` on both platforms | manual-only | ⬜ pending |

*Status: ⬜ pending · ✅ green · ❌ red · ⚠️ flaky*

---

## Wave 0 Requirements

- [ ] `tests/cli_tests.rs` — stubs for DIST-03 CLI argument tests (help, watch-dir, max-agents, no-splash)
- [ ] `tests/animation_tests.rs` — stubs for fade-in/fade-out progress tests

*Existing `cargo test` infrastructure covers the framework requirement.*

---

## Manual-Only Verifications

| Behavior | Requirement | Why Manual | Test Instructions |
|----------|-------------|------------|-------------------|
| Binary runs on Linux | DIST-02 | Cross-platform; requires Linux environment or CI | Build with `cargo build --release` on a Linux VM or GitHub Actions matrix |

---

## Validation Sign-Off

- [ ] All tasks have `<automated>` verify or Wave 0 dependencies
- [ ] Sampling continuity: no 3 consecutive tasks without automated verify
- [ ] Wave 0 covers all MISSING references
- [ ] No watch-mode flags
- [ ] Feedback latency < 15s
- [ ] `nyquist_compliant: true` set in frontmatter

**Approval:** pending
