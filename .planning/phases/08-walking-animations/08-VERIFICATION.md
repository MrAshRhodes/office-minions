---
phase: 08-walking-animations
verified: 2026-03-14T19:19:53Z
status: human_needed
score: 5/5 requirements accounted for
re_verification: true
---

# Phase 8: Walking Animations Verification Report

**Phase Goal:** Rebuild the missing Phase 8 verification record from shipped code and targeted tests, while leaving the missing non-debug filtered-session proof explicit until Phase 10 Plan 02 closes it.  
**Verified:** 2026-03-14T19:19:53Z  
**Status:** human_needed  
**Re-verification:** Yes - Phase 8 shipped earlier, but the phase-level verification artifact was rebuilt during Phase 10.

---

## Goal Achievement

### Observable Truths

| # | Truth | Status | Evidence |
|---|-------|--------|----------|
| 1 | Phase 8 now has a real verification artifact at `.planning/phases/08-walking-animations/08-VERIFICATION.md` instead of summary-only proof | VERIFIED | This file exists and maps every `WALK-*` requirement to current code, commands, and manual evidence slots |
| 2 | Route planning, movement cadence, collision coverage, anchor rendering, and blink suppression are all traced to the current codebase rather than plan frontmatter | VERIFIED | `src/app.rs`, `src/render/office.rs`, `tests/render_tests.rs`, `tests/app_tests.rs`, `tests/agent_lifecycle_tests.rs`, and the targeted walking suite all align |
| 3 | The current repo state includes narrow proof-hardening for desk-to-pad routing, live-anchor rendering, moving overlays, and fade-from-anchor behavior | VERIFIED | `preferred_activity_pad_for_desk`, `agent_render_anchor`, `clamp_label_x`, `moving_agent_renders_at_walk_anchor`, `moving_bubble_and_label_follow_anchor`, `fade_out_from_walk_position`, `test_app_new_debug_prefers_nearest_activity_pad_per_desk` |
| 4 | `WALK-03` is fully closed by automated evidence alone, while the other walking requirements remain honest `PARTIAL` rows until a non-debug filtered live proof is archived | VERIFIED | Requirements table below marks only `WALK-03` as `SATISFIED`; `WALK-01`, `WALK-02`, `WALK-04`, and `WALK-05` still point to the pending Plan 10-02 checkpoint |
| 5 | This audit stayed inside walking verification closure and did not widen into watcher debt, renderer redesign, or unrelated validation cleanup | VERIFIED | Verification used `cargo build` and `cargo test --test render_tests --test app_tests --test agent_lifecycle_tests` only; full watcher suite remains deferred per Phase 8 debt notes |

**Score:** 5/5 truths verified

### Required Artifacts

| Artifact | Provides | Status | Evidence |
|----------|----------|--------|----------|
| `.planning/phases/08-walking-animations/08-VERIFICATION.md` | Working Phase 8 requirement-by-requirement evidence matrix and manual-proof placeholders | VERIFIED | Present with explicit `PARTIAL` vs `SATISFIED` requirement status |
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
| Phase 10 live proof | This verification matrix | The remaining `PARTIAL` walking rows require one archived non-debug filtered-session run before they can be promoted honestly | WIRED BUT PENDING | Plan 10-02 checkpoint definition and manual evidence table below |

---

## Requirements Coverage

| Requirement | Description | Implementing Plans | Current Verdict | Code Evidence | Automated Evidence | Manual Evidence |
|-------------|-------------|--------------------|-----------------|---------------|--------------------|-----------------|
| `WALK-01` | Agents walk between desk and activity zones using A* pathfinding on state change | 08-01, 08-02 | PARTIAL | `plan_route`, `sync_walking_targets`, `preferred_activity_pad_for_desk`, `OfficeMap::neighbors`, `desk_anchor`, `activity_pads` | `walking_route_created_on_state_change`, `walking_reroute_after_stability_window`, `test_app_new_debug_prefers_nearest_activity_pad_per_desk`, `cargo build`, `cargo test --test render_tests --test app_tests --test agent_lifecycle_tests` | Pending Plan 10-02 non-debug filtered-session proof showing a real matching session walks between desk and activity pads while a control session stays excluded |
| `WALK-02` | Walking uses cardinal-only movement at roughly 2-3 ticks per cell | 08-01, 08-02 | PARTIAL | `OfficeMap::neighbors`, `WALK_TICKS_PER_CELL`, `advance_walking` | `office_map_neighbors_cardinal_only`, `walking_advances_every_three_ticks`, `cargo test --test render_tests --test app_tests --test agent_lifecycle_tests` | Pending Plan 10-02 approval that the non-debug filtered run reads as smooth, readable motion rather than merely technically moving |
| `WALK-03` | Office collision map derived from furniture layout prevents walking through walls and desks | 08-01 | SATISFIED | `OfficeMap::from_layout`, blocker rectangles in `src/render/office.rs`, `desk_anchor`, `activity_pads` | `office_map_blocks_furniture_cells`, `office_map_anchors_walkable`, `office_map_neighbors_cardinal_only`, `cargo test --test render_tests` | Not required |
| `WALK-04` | Walking agents render at their path position, with labels and speech bubbles attached to the moving anchor | 08-03 | PARTIAL | `render_agents`, `agent_render_anchor`, `anchor_to_sprite_origin`, `anchor_to_label_row`, `clamp_label_x`, `render_speech_bubble` | `moving_agent_renders_at_walk_anchor`, `moving_bubble_and_label_follow_anchor`, `fade_out_from_walk_position`, `cargo test --test render_tests --test agent_lifecycle_tests` | Pending Plan 10-02 proof showing a real filtered session keeps at least one moving label and one moving speech bubble attached and readable during movement |
| `WALK-05` | Walk animation suppresses blink during movement and blink resumes after arrival | 08-02, 08-03 | PARTIAL | `advance_walking`, live walk-frame branch in `render_agents`, `walk_sprite` selection when `agent.walk.is_some()` | `walking_uses_walk_sprite_and_no_blink`, `blink_resumes_after_walk_completion`, `cargo test --test render_tests --test app_tests` | Pending Plan 10-02 review that the non-debug filtered run still reads cleanly with blink suppressed during travel and normal blinking resumed after arrival |

**Current requirement status:** 1 `SATISFIED`, 4 `PARTIAL`, 0 `BLOCKED`

### Manual Evidence Record

| Requirement | Live review focus | Checkpoint result | Reviewer notes / evidence |
|-------------|-------------------|-------------------|---------------------------|
| `WALK-01` | Real filtered-session desk/activity travel outside debug mode | PENDING | Plan 10-02 must run `cargo run -- --no-splash --project-dir "$(pwd)"`, confirm a matching session walks in the filtered office, and record the control-session exclusion check |
| `WALK-02` | Motion readability at the shipped 3-tick cadence | PENDING | Plan 10-02 must confirm the non-debug filtered motion reads clearly in a live terminal, not just in tests or debug mode |
| `WALK-04` | Moving label and speech-bubble attachment in the filtered live scene | PENDING | Plan 10-02 must observe at least one moving label and one moving speech bubble staying attached, clamped, and readable during a real walk |
| `WALK-05` | Walk-frame readability with blink suppressed during transit | PENDING | Plan 10-02 must confirm the live filtered run shows clean walk frames during travel and normal blink behavior after arrival |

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
| `rg -n "WALK-01|WALK-02|WALK-03|WALK-04|WALK-05|Manual Evidence|live filtered" .planning/phases/08-walking-animations/08-VERIFICATION.md` | Traceability sanity for this matrix | PENDING UNTIL PLAN 10-02 CLOSEOUT |

Observed totals during Phase 10 Plan 01:

- `tests/render_tests.rs`: 50 passed
- `tests/app_tests.rs`: 60 passed
- `tests/agent_lifecycle_tests.rs`: 17 passed

## Human Verification Record

The only human approval currently on file for walking is the 2026-03-14 debug run recorded in `08-03-SUMMARY.md`. That approval is lineage only. It is not sufficient to close the archive gap because the missing proof is specifically the non-debug filtered-session flow.

## Summary

Phase 8 now has a working verification artifact assembled from the current codebase and the targeted walking suite. `WALK-03` is fully satisfied by automated evidence, and the remaining walking requirements are traced cleanly into concrete code/tests while staying honestly `PARTIAL` until Plan 10-02 captures one archived non-debug filtered-session proof for motion readability, overlay attachment, and blink suppression in the real live scene.

---
_Verified: 2026-03-14T19:19:53Z_  
_Verifier: Codex (Phase 10 Plan 01 execution)_
