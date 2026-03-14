---
phase: 08-walking-animations
verified: 2026-03-14T19:42:42Z
status: passed
score: 5/5 requirements satisfied
re_verification: true
---

# Phase 8: Walking Animations Verification Report

**Phase Goal:** Rebuild the missing Phase 8 verification record from shipped code and targeted tests, then close it with one archived non-debug filtered-session proof for the live walking experience.  
**Verified:** 2026-03-14T19:42:42Z  
**Status:** passed  
**Re-verification:** Yes - Phase 8 shipped earlier, but the phase-level verification artifact was rebuilt during Phase 10.

---

## Goal Achievement

### Observable Truths

| # | Truth | Status | Evidence |
|---|-------|--------|----------|
| 1 | Phase 8 now has a real verification artifact at `.planning/phases/08-walking-animations/08-VERIFICATION.md` instead of summary-only proof | VERIFIED | This file exists and maps every `WALK-*` requirement to current code, commands, and manual evidence slots |
| 2 | Route planning, movement cadence, collision coverage, anchor rendering, and blink suppression are all traced to the current codebase rather than plan frontmatter | VERIFIED | `src/app.rs`, `src/render/office.rs`, `tests/render_tests.rs`, `tests/app_tests.rs`, `tests/agent_lifecycle_tests.rs`, and the targeted walking suite all align |
| 3 | The current repo state includes narrow proof-hardening for desk-to-pad routing, live-anchor rendering, moving overlays, and fade-from-anchor behavior | VERIFIED | `preferred_activity_pad_for_desk`, `agent_render_anchor`, `clamp_label_x`, `moving_agent_renders_at_walk_anchor`, `moving_bubble_and_label_follow_anchor`, `fade_out_from_walk_position`, `test_app_new_debug_prefers_nearest_activity_pad_per_desk` |
| 4 | The archived non-debug live proof now closes the subjective walking rows that automation alone could not finish honestly | VERIFIED | `.planning/phases/10-walking-verification-and-live-proof/10-LIVE-PROOF.md` records approved filtered-session motion, negative-control exclusion, overlay attachment, and `--all` comparison |
| 5 | This audit stayed inside walking verification closure and did not widen into watcher debt, renderer redesign, or unrelated validation cleanup | VERIFIED | Verification used `cargo build` and `cargo test --test render_tests --test app_tests --test agent_lifecycle_tests` only; full watcher suite remains deferred per Phase 8 debt notes |

**Score:** 5/5 truths verified

### Required Artifacts

| Artifact | Provides | Status | Evidence |
|----------|----------|--------|----------|
| `.planning/phases/08-walking-animations/08-VERIFICATION.md` | Final Phase 8 requirement-by-requirement evidence matrix | VERIFIED | Present with all `WALK-*` requirements finalized |
| `src/app.rs` | Walking state, desk/activity target routing, cadence, reroute timing, and blink suppression | VERIFIED | `plan_route`, `sync_walking_targets`, `advance_walking`, `preferred_activity_pad_for_desk`, `WALK_TICKS_PER_CELL` |
| `src/render/office.rs` | Canonical `OfficeMap`, live-anchor rendering, attached overlays, and office-bound clamping | VERIFIED | `OfficeMap::from_layout`, `anchor_to_sprite_origin`, `anchor_to_label_row`, `render_agents`, `agent_render_anchor`, `render_speech_bubble` |
| `tests/render_tests.rs` | Render-level proof for blocker coverage, cardinal neighbors, live-anchor rendering, overlay following, and walk-frame selection | VERIFIED | `office_map_blocks_furniture_cells`, `office_map_anchors_walkable`, `office_map_neighbors_cardinal_only`, `moving_agent_renders_at_walk_anchor`, `moving_bubble_and_label_follow_anchor`, `walking_uses_walk_sprite_and_no_blink` |
| `tests/app_tests.rs` | Tick-cadence and blink-recovery proof for walking behavior | VERIFIED | `walking_advances_every_three_ticks`, `blink_resumes_after_walk_completion`, `test_app_new_debug_prefers_nearest_activity_pad_per_desk` |
| `tests/agent_lifecycle_tests.rs` | Lifecycle proof for route creation, reroute timing, and fade-out from a walked anchor | VERIFIED | `walking_route_created_on_state_change`, `walking_reroute_after_stability_window`, `fade_out_from_walk_position` |
| `.planning/phases/08-walking-animations/08-01-SUMMARY.md` through `08-03-SUMMARY.md` | Plan lineage and implementation provenance | VERIFIED AS LINEAGE | Historical context only; not primary proof |

### Key Link Verification

| From | To | Via | Status | Evidence |
|------|----|-----|--------|----------|
| `src/app.rs plan_route()/sync_walking_targets()` | `tests/agent_lifecycle_tests.rs` | Real route creation and reroute timing must come from the shipped walking planner, not from summaries | WIRED | `walking_route_created_on_state_change`, `walking_reroute_after_stability_window` |
| `src/app.rs WALK_TICKS_PER_CELL/advance_walking()` | `tests/app_tests.rs` | Cadence and blink recovery require executable app-level proof | WIRED | `walking_advances_every_three_ticks`, `blink_resumes_after_walk_completion` |
| `src/render/office.rs OfficeMap` | `tests/render_tests.rs` | Furniture-derived blockers and cardinal neighbors must be proved from the current office geometry seam | WIRED | `office_map_blocks_furniture_cells`, `office_map_anchors_walkable`, `office_map_neighbors_cardinal_only` |
| `src/render/office.rs render_agents()` | `tests/render_tests.rs` and `tests/agent_lifecycle_tests.rs` | Anchor-based sprite placement, overlay attachment, and fade behavior must cite the live render path | WIRED | `moving_agent_renders_at_walk_anchor`, `moving_bubble_and_label_follow_anchor`, `fade_out_from_walk_position` |
| Phase 10 live proof | This verification matrix | The archived non-debug filtered-session run supplies the missing manual evidence for readability, overlay attachment, and negative-control filtering | WIRED | `.planning/phases/10-walking-verification-and-live-proof/10-LIVE-PROOF.md` |

---

## Requirements Coverage

| Requirement | Description | Implementing Plans | Final Verdict | Code Evidence | Automated Evidence | Manual Evidence |
|-------------|-------------|--------------------|-----------------|---------------|--------------------|-----------------|
| `WALK-01` | Agents walk between desk and activity zones using A* pathfinding on state change | 08-01, 08-02 | SATISFIED | `plan_route`, `sync_walking_targets`, `preferred_activity_pad_for_desk`, `OfficeMap::neighbors`, `desk_anchor`, `activity_pads` | `walking_route_created_on_state_change`, `walking_reroute_after_stability_window`, `test_app_new_debug_prefers_nearest_activity_pad_per_desk`, `cargo build`, `cargo test --test render_tests --test app_tests --test agent_lifecycle_tests` | `10-LIVE-PROOF.md` approved filtered-session run confirmed a real matching session walked while a control session stayed excluded until `--all` mode |
| `WALK-02` | Walking uses cardinal-only movement at roughly 2-3 ticks per cell | 08-01, 08-02 | SATISFIED | `OfficeMap::neighbors`, `WALK_TICKS_PER_CELL`, `advance_walking` | `office_map_neighbors_cardinal_only`, `walking_advances_every_three_ticks`, `cargo test --test render_tests --test app_tests --test agent_lifecycle_tests` | `10-LIVE-PROOF.md` approved the non-debug filtered motion as readable at the shipped cadence |
| `WALK-03` | Office collision map derived from furniture layout prevents walking through walls and desks | 08-01 | SATISFIED | `OfficeMap::from_layout`, blocker rectangles in `src/render/office.rs`, `desk_anchor`, `activity_pads` | `office_map_blocks_furniture_cells`, `office_map_anchors_walkable`, `office_map_neighbors_cardinal_only`, `cargo test --test render_tests` | Not required |
| `WALK-04` | Walking agents render at their path position, with labels and speech bubbles attached to the moving anchor | 08-03 | SATISFIED | `render_agents`, `agent_render_anchor`, `anchor_to_sprite_origin`, `anchor_to_label_row`, `clamp_label_x`, `render_speech_bubble` | `moving_agent_renders_at_walk_anchor`, `moving_bubble_and_label_follow_anchor`, `fade_out_from_walk_position`, `cargo test --test render_tests --test agent_lifecycle_tests` | `10-LIVE-PROOF.md` approved a real filtered session with at least one moving label and speech bubble staying attached and readable |
| `WALK-05` | Walk animation suppresses blink during movement and blink resumes after arrival | 08-02, 08-03 | SATISFIED | `advance_walking`, live walk-frame branch in `render_agents`, `walk_sprite` selection when `agent.walk.is_some()` | `walking_uses_walk_sprite_and_no_blink`, `blink_resumes_after_walk_completion`, `cargo test --test render_tests --test app_tests` | `10-LIVE-PROOF.md` approved the live filtered run as visually clean during transit and normal after arrival |

**Current requirement status:** 5 `SATISFIED`, 0 `PARTIAL`, 0 `BLOCKED`

### Manual Evidence Record

| Requirement | Live review focus | Checkpoint result | Reviewer notes / evidence |
|-------------|-------------------|-------------------|---------------------------|
| `WALK-01` | Real filtered-session desk/activity travel outside debug mode | APPROVED | Reviewer approved `cargo run -- --no-splash --project-dir "$(pwd)"`; matching session(s) appeared, walked in the filtered office, and the control session stayed excluded until `--all` |
| `WALK-02` | Motion readability at the shipped 3-tick cadence | APPROVED | Reviewer approved the non-debug filtered walking cadence as readable in the live terminal scene |
| `WALK-04` | Moving label and speech-bubble attachment in the filtered live scene | APPROVED | Reviewer approved at least one moving label and one moving speech bubble remaining attached, readable, and anchored during motion |
| `WALK-05` | Walk-frame readability with blink suppressed during transit | APPROVED | Reviewer approved the live filtered walking presentation, closing the remaining subjective blink/walk-frame readability check |

---

## Proof Hardening Performed

This audit relied on the current worktree as the source of truth and kept the hardening budget narrow:

- Added nearest-pad routing proof in `src/app.rs` plus `tests/app_tests.rs`
  - `preferred_activity_pad_for_desk` now derives the default activity pad from desk distance instead of persona modulo selection.
  - `test_app_new_debug_prefers_nearest_activity_pad_per_desk` proves each debug agent prefers the nearest pad with the existing tie-break rule.
- Added live-anchor render proof in `tests/render_tests.rs`
  - `moving_agent_renders_at_walk_anchor` proves the sprite renders at `walk_anchor`, not back at the desk slot.
  - `moving_bubble_and_label_follow_anchor` proves labels and speech bubbles stay attached and clamped inside the office interior when the anchor moves.
  - `walking_uses_walk_sprite_and_no_blink` proves the walk-frame render path wins over blink pose selection while moving.
- Added fade-position lifecycle proof in `tests/agent_lifecycle_tests.rs`
  - `fade_out_from_walk_position` proves a fading agent stays anchored at its last walked cell instead of snapping back to the desk.

No watcher tests, renderer redesign, or extra verification infrastructure were added.

## Test Coverage

| Command | Scope | Result |
|---------|-------|--------|
| `cargo build` | Compile sanity for the shipped walking/runtime code | PASS |
| `cargo test --test render_tests --test app_tests --test agent_lifecycle_tests` | Targeted render, app-state, and lifecycle proof for walking behavior | PASS |
| `rg -n "WALK-01|WALK-02|WALK-03|WALK-04|WALK-05|Manual Evidence|live filtered" .planning/phases/08-walking-animations/08-VERIFICATION.md` | Traceability sanity for this matrix | PASS |

Observed totals during Phase 10 Plan 01:

- `tests/render_tests.rs`: 50 passed
- `tests/app_tests.rs`: 60 passed
- `tests/agent_lifecycle_tests.rs`: 17 passed

## Human Verification Record

The archived approval that closes the gap is `.planning/phases/10-walking-verification-and-live-proof/10-LIVE-PROOF.md`, captured from the non-debug filtered-session flow on 2026-03-14. The earlier debug approval in `08-03-SUMMARY.md` remains lineage only.

## Summary

Phase 8 now has a complete verification artifact assembled from the current codebase, the targeted walking suite, and one archived non-debug filtered-session proof. The final manual evidence closes the subjective walking rows without widening scope beyond verification, so all five `WALK-*` requirements are now satisfied.

---
_Verified: 2026-03-14T19:42:42Z_  
_Verifier: Codex (Phase 10 Plan 02 execution)_
