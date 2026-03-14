---
phase: 10
slug: walking-verification-and-live-proof
status: draft
nyquist_compliant: false
wave_0_complete: false
created: 2026-03-14
---

# Phase 10 — Validation Strategy

> Per-phase validation contract for feedback sampling during execution.

---

## Test Infrastructure

| Property | Value |
|----------|-------|
| **Framework** | Rust built-in (`cargo test`) plus manual terminal verification |
| **Config file** | none (uses Cargo test discovery) |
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
| 10-01-01 | 01 | 0 | WALK-01, WALK-02, WALK-03, WALK-04, WALK-05 | compile + targeted regression | `cargo build && cargo test --test render_tests --test app_tests --test agent_lifecycle_tests 2>&1` | ✅ existing | ⬜ pending |
| 10-01-02 | 01 | 0 | WALK-01, WALK-02, WALK-03, WALK-04, WALK-05 | traceability audit | `rg -n "WALK-01|WALK-02|WALK-03|WALK-04|WALK-05|walking_|OfficeMap|walk_anchor" src tests .planning/phases/08-walking-animations .planning/milestones/v1.1-MILESTONE-AUDIT.md` | ✅ existing | ⬜ pending |
| 10-02-01 | 02 | 1 | FILTER-01, FILTER-02, FILTER-04, WALK-01, WALK-02, WALK-04, WALK-05 | manual live proof | `cargo run -- --no-splash --project-dir "$(pwd)"` | ✅ existing | ⬜ pending |
| 10-02-02 | 02 | 1 | FILTER-02, WALK-01, WALK-04 | negative-control comparison | `cargo run -- --all --no-splash` | ✅ existing | ⬜ pending |
| 10-02-03 | 02 | 1 | WALK-01, WALK-02, WALK-03, WALK-04, WALK-05 | targeted regression + audit refresh | `cargo test --test render_tests --test app_tests --test agent_lifecycle_tests 2>&1 && rg -n "WALK-01|WALK-02|WALK-03|WALK-04|WALK-05|satisfied|Phase 8|live filtered office scene" .planning/phases/08-walking-animations/08-VERIFICATION.md .planning/milestones/v1.1-MILESTONE-AUDIT.md .planning/ROADMAP.md .planning/REQUIREMENTS.md` | ✅ existing | ⬜ pending |

*Status: ⬜ pending · ✅ green · ❌ red · ⚠️ flaky*

---

## Wave 0 Requirements

- [ ] Existing infrastructure covers this phase; no new framework installation is needed
- [ ] Confirm the targeted walking/render/lifecycle suite still proves the cited `WALK-*` behaviors before relying on it in `08-VERIFICATION.md`
- [ ] Add narrow missing tests only if the evidence audit finds a real proof gap

---

## Manual-Only Verifications

| Behavior | Requirement | Why Manual | Test Instructions |
|----------|-------------|------------|-------------------|
| Real filtered-session walking is readable outside debug mode | `WALK-01`, `WALK-02`, `WALK-04` | Real JSONL-driven motion smoothness/readability and terminal rendering are not covered by automated tests | Run `cargo run -- --no-splash --project-dir "$(pwd)"`, trigger live activity changes from a matching session, and confirm the filtered office shows smooth cardinal travel at readable cadence rather than only technically moving |
| Non-matching session is excluded from the filtered scene and appears in all-project mode | `FILTER-01`, `FILTER-02`, `FILTER-04`, `WALK-01` | The archive gap is specifically the combined Phase 6 -> Phase 8 flow, so negative-control evidence must be explicit | Keep one control session in a different repo, confirm it is absent in the filtered run, then run `cargo run -- --all --no-splash` once and confirm the control session appears there |
| Labels and speech bubbles stay attached and readable during movement in the live filtered run | `WALK-04`, `WALK-05` | Overlay readability in a dynamic TUI scene is subjective and not fully capturable by unit tests | Observe at least one moving label and one moving speech bubble during the filtered live run and record the result in the archived proof note plus `08-VERIFICATION.md` |
| Archived live proof artifact clearly states command, setup, negative-control check, and reviewer observations | `WALK-01`, `WALK-02`, `WALK-04`, `WALK-05` | Audit quality depends on the artifact being precise and reviewable, not merely present | Check the Phase 10 proof note after capture and confirm it records non-debug execution, matching/control session setup, filtered-vs-all comparison, observed movement readability, overlay attachment, and reviewer/date |

---

## Validation Sign-Off

- [ ] All tasks have `<automated>` verify or clear manual-gate justification
- [ ] Sampling continuity: no 3 consecutive tasks without automated verify
- [ ] Wave 0 covers all missing references
- [ ] No watch-mode flags
- [ ] Feedback latency < 20s
- [ ] `nyquist_compliant: true` set in frontmatter

**Approval:** pending
