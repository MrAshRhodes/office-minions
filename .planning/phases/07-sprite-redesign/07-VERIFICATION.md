---
phase: 07-sprite-redesign
verified: 2026-03-14T17:24:05Z
status: partial
score: 7/7 requirements traced; 3 SATISFIED, 4 PARTIAL awaiting the blocking Plan 09-02 human review
re_verification: true
---

# Phase 7: Sprite Redesign Verification Report

**Phase Goal:** Replace the old persona set with a full 30-worker + Easter egg 7x7 sprite roster whose poses, blink variants, walk frames, and 7x7 runtime layout are backed by concrete evidence instead of summary claims.
**Verified:** 2026-03-14T17:24:05Z
**Status:** partial
**Re-verification:** Yes - Phase 7 implementation shipped earlier, but the phase-level verification artifact was missing until Phase 9.

---

## Goal Achievement

### Observable Truths

Sourced from `09-01-PLAN.md` must-haves and the Phase 7 roadmap requirements.

| # | Truth | Status | Evidence |
|---|-------|--------|----------|
| 1 | The shipped sprite roster is 7x7 and covers the full 30 regular workers plus 10 Easter egg personas | VERIFIED | `src/render/sprites.rs:39-48`, `src/render/sprites.rs:6232-6257`, `src/render/sprites.rs:6529-6532`, `cargo test --lib` |
| 2 | Blink variants exist for every pose and use the shared eye positions in the shipped lookup tables | VERIFIED | `src/render/sprites.rs:6245-6246`, `src/render/sprites.rs:6444-6464`, `tests/render_tests.rs:375-503`, `cargo test --lib`, `cargo test --test render_tests` |
| 3 | Walk-frame availability is proved from the shipped lookup tables and current renderer, not from planning intent alone | VERIFIED | `src/render/sprites.rs:6250-6288`, `src/render/sprites.rs:6514-6547`, `tests/render_tests.rs:654-686`, `cargo test --lib`, `cargo test --test render_tests` |
| 4 | 7x7 desk layout, label rows, tint behavior, and bubble rendering are backed by current render code and automated tests | VERIFIED | `src/render/office.rs:34-51`, `src/render/office.rs:264-266`, `src/render/office.rs:632-804`, `src/render/office.rs:1150-1165`, `tests/render_tests.rs:556-753`, `cargo test --lib`, `cargo test --test render_tests` |
| 5 | Easter egg assignment uses a dedicated reserved pool with a low-probability gate in the shipped app code | VERIFIED | `src/app.rs:469-525`, `src/app.rs:660-670`, `src/app.rs:1280-1294`, `cargo test --lib` |
| 6 | No Phase 10 live walking or filtered-session proof has been pulled into this sprite closure phase | VERIFIED | This report cites only Phase 7/9 artifacts plus `cargo build`, `cargo test --lib`, and `cargo test --test render_tests --test app_tests --test agent_lifecycle_tests` |

**Score:** 6/6 truths verified

---

### Required Artifacts

| Artifact | Provides | Status | Evidence |
|----------|----------|--------|----------|
| `src/render/sprites.rs` | 7x7 sprite dimensions, full roster counts, `POSES`, `BLINK_POSES`, `WALK_POSES`, `pose_sprite()`, `walk_sprite()` | VERIFIED | `src/render/sprites.rs:39-48`, `src/render/sprites.rs:6232-6288` |
| `src/render/office.rs` | 7x7-aware slot math, label placement, tint/render behavior, speech bubble placement | VERIFIED | `src/render/office.rs:34-51`, `src/render/office.rs:264-266`, `src/render/office.rs:632-804` |
| `src/app.rs` | persona assignment, blink cadence, Easter egg pool behavior | VERIFIED | `src/app.rs:385`, `src/app.rs:469-525`, `src/app.rs:660-670`, `src/app.rs:1193-1196` |
| `tests/render_tests.rs` | render-level proof for 7x7 layout, pose/blink coverage, walk rendering, and multi-agent office output | VERIFIED | `tests/render_tests.rs:364-686`, `tests/render_tests.rs:693-753` |
| `tests/app_tests.rs` | blink timing behavior and application-level runtime proof that walking suppresses blink cadence | VERIFIED | `tests/app_tests.rs:264-474` |
| `.planning/phases/07-sprite-redesign/07-01-SUMMARY.md` through `07-04-SUMMARY.md` | plan lineage and historical implementation context only, not primary verification | VERIFIED AS LINEAGE | Phase summaries describe implementation order; this report treats them as provenance, not proof |

All required artifacts exist and were inspected against the current repo state rather than older draft validation prose.

---

### Key Link Verification

| From | To | Via | Status | Evidence |
|------|----|-----|--------|----------|
| `src/render/sprites.rs walk_sprite()` | Phase 7 verification matrix | Walk-frame existence and selection must come from `WALK_POSES`, not plan summaries | WIRED | `src/render/sprites.rs:6250-6288`, `src/render/sprites.rs:6514-6547`, `tests/render_tests.rs:654-686` |
| `src/render/office.rs` | `tests/render_tests.rs` | 7x7 layout, tint, labels, and bubbles need render-level proof | WIRED | `src/render/office.rs:632-804`, `src/render/office.rs:1150-1165`, `tests/render_tests.rs:556-753` |
| `src/app.rs` | `tests/app_tests.rs` | blink timing and runtime walk/blink interaction must cite executable proof | WIRED | `src/app.rs:385`, `src/app.rs:1193-1196`, `tests/app_tests.rs:264-474` |
| `src/app.rs next_persona()` | Phase 7 verification matrix | Easter egg pool bounds and low-probability gate must come from shipped assignment code | WIRED | `src/app.rs:660-670`, `src/app.rs:1280-1294` |

All 4 key links are verified against the current codebase.

---

### Requirements Coverage

| Requirement | Description | Implementing Plans | Final Verdict | Code Evidence | Automated Evidence | Manual Evidence Placeholder |
|-------------|-------------|--------------------|--------|---------------|--------------------|----------------------|
| `SPRITE-01` | 7x7 32-bit-style roster for the shipped persona pool | 07-01, 07-02, 07-03, 07-04 | PARTIAL | `src/render/sprites.rs:39-48`, `src/render/sprites.rs:6232-6257` | `render::sprites::tests::test_sprite_type_dimensions` (`src/render/sprites.rs:6424-6441`), `render::sprites::tests::test_all_personas_in_arrays` (`src/render/sprites.rs:6529-6532`), `test_pose_count` (`tests/render_tests.rs:364-372`), `test_sprite_7x7_coverage` (`tests/render_tests.rs:386-404`) | Plan 09-02: `cargo run -- --debug --no-splash` to confirm the shipped roster still reads as intentional retro console sprite art in the terminal |
| `SPRITE-02` | Personas remain visually distinct without relying only on colour | 07-02, 07-03, 07-04 | PARTIAL | Authored and generated persona tables in `src/render/sprites.rs:5383-6257` | `render::sprites::tests::test_sprite_outline_not_empty` (`src/render/sprites.rs:6468-6487`), `test_personas_visually_distinct` (`tests/render_tests.rs:526-549`) | Plan 09-02: manual silhouette review is still required because the current pairwise-difference test counts colour deltas as evidence and cannot fully prove colour-independent readability |
| `SPRITE-03` | Each persona has idle, working, and waiting poses | 07-02, 07-03, 07-04 | SATISFIED | `src/render/sprites.rs:6232-6243`, `src/app.rs:214-223` | `render::sprites::tests::test_sprites_poses_distinct` (`src/render/sprites.rs:6490-6511`), `test_pose_count` (`tests/render_tests.rs:364-372`), `test_poses_distinct` (`tests/render_tests.rs:460-484`) | None required beyond normal live spot-checking in Plan 09-02 |
| `SPRITE-04` | Blink variants exist for all three poses per persona | 07-01, 07-03, 07-04 | SATISFIED | `src/render/sprites.rs:6245-6246`, `src/render/sprites.rs:6271-6277`, `src/app.rs:1193-1196` | `render::sprites::tests::test_blink_macro_eye_positions` (`src/render/sprites.rs:6444-6464`), `test_blink_pose_count` (`tests/render_tests.rs:375-383`), `test_blink_pose_differs` (`tests/render_tests.rs:486-503`), `test_blink_cycle_activates` / `test_blink_offset_staggers_agents` (`tests/app_tests.rs:326-380`) | Optional runtime spot-check only; automated proof is sufficient for the requirement itself |
| `SPRITE-05` | Two walk-cycle pose frames exist for each persona | 07-02, 07-03, 07-04 | SATISFIED | `src/render/sprites.rs:6250-6258`, `src/render/sprites.rs:6285-6288` | `render::sprites::tests::test_walk_sprite_dimensions` (`src/render/sprites.rs:6514-6527`), `render::sprites::tests::test_walk_frames_are_distinct` (`src/render/sprites.rs:6529-6545`), `walking_uses_walk_sprite_and_no_blink` (`tests/render_tests.rs:654-686`) | None required for availability; Plan 09-02 may still visually confirm readability during the live debug pass |
| `SPRITE-06` | 7x7 desk layout, tint loops, labels, and bubble offsets function correctly | 07-01, 07-04 | PARTIAL | `src/render/office.rs:34-51`, `src/render/office.rs:264-266`, `src/render/office.rs:632-804` | `render::office::tests::test_layout_constants_7x7` (`src/render/office.rs:1150-1153`), `render::office::tests::test_cluster_fits_min_width` (`src/render/office.rs:1158-1165`), `render::sprites::tests::test_apply_status_tint_7x7` / `test_apply_status_tint_preserves_foreground_palette` (`src/render/sprites.rs:6534-6594`), `moving_bubble_and_label_follow_anchor` (`tests/render_tests.rs:592-652`), `test_full_office_render_7x7_multiple_agents` (`tests/render_tests.rs:693-753`) | Plan 09-02: live debug review must confirm there is no clipping or palette-flattening regression in the terminal scene |
| `SPRITE-07` | Rare Easter egg sprites come from a reserved low-probability assignment path | 07-03, 07-04 | PARTIAL | `src/app.rs:469-525`, `src/app.rs:660-670`, `src/render/sprites.rs:5634-6257` | `app::tests::test_easter_egg_pool_bounds` (`src/app.rs:1280-1294`) proves the reserved pool contents; `cargo build` plus current code inspection confirms the low-probability gate is `roll < 13` in both initialization and runtime assignment paths (`src/app.rs:517-518`, `src/app.rs:669-670`) | Plan 09-02: live debug review must confirm at least one Easter egg sprite reads as an intentional hidden-delight character rather than malformed noise |

**Current requirement status:** 3 `SATISFIED`, 4 `PARTIAL`, 0 `BLOCKED`

`PARTIAL` here means the automated proof is real but the remaining gap is explicitly subjective and deferred to the human verification step in Plan `09-02`, not hidden behind summary prose.

### Manual Evidence Placeholders

Fill these rows during the blocking Plan `09-02` checkpoint after running `cargo run -- --debug --no-splash`.

| Requirement | Live review focus | Checkpoint result | Reviewer notes / evidence |
|-------------|-------------------|-------------------|---------------------------|
| `SPRITE-01` | Retro console readability across several regular personas | `PENDING HUMAN VERIFY` | `[record which personas were inspected and whether the roster reads as intentional retro sprite art]` |
| `SPRITE-02` | Colour-independent silhouette/accessory distinction | `PENDING HUMAN VERIFY` | `[record the personas compared and the silhouette cues that stayed readable without relying only on colour]` |
| `SPRITE-06` | 7x7 runtime composition: labels, bubbles, tint/fade, no clipping | `PENDING HUMAN VERIFY` | `[record the transitions observed and whether any clipping, detachment, or palette flattening was seen]` |
| `SPRITE-07` | Easter egg recognizability as a deliberate hidden-delight sprite | `PENDING HUMAN VERIFY` | `[record the Easter egg persona observed and whether it read as an intentional reference]` |

---

### Proof Hardening Performed

One proof-hardening change was required during this audit:

- Added `render::sprites::tests::test_walk_frames_are_distinct` in `src/render/sprites.rs:6529-6545`
  - Why: the shipped code already proved walk-frame presence, but not that frame 0 and frame 1 are materially different across the roster.
  - Result: `SPRITE-05` no longer relies on summary claims alone; the current lib suite proves both frames exist and differ.

No runtime bug fixes were required. The current implementation passed `cargo build`, `cargo test --lib`, and `cargo test --test render_tests --test app_tests --test agent_lifecycle_tests` after the proof-hardening test was added.

---

### Test Coverage

| Command | Scope | Result |
|---------|-------|--------|
| `cargo build` | Current compile sanity for the shipped sprite/runtime code | PASS |
| `cargo test --lib` | 19 sprite/app/render unit tests, including roster dimensions, blink tables, walk-frame existence/distinctness, and Easter egg pool bounds | PASS |
| `cargo test --test render_tests --test app_tests --test agent_lifecycle_tests` | 127 targeted integration/render/runtime tests covering 7x7 render behavior, blink timing, walk rendering, overlays, and lifecycle interaction | PASS |

Targeted suite totals observed during this audit:

- `cargo test --lib`: 19 passed
- `cargo test --test render_tests`: 50 passed
- `cargo test --test app_tests`: 60 passed
- `cargo test --test agent_lifecycle_tests`: 17 passed

---

### Human Verification Required

These checks are intentionally deferred to Plan `09-02` because they require human judgment:

1. **Retro art readability (`SPRITE-01`)**
   - Run: `cargo run -- --debug --no-splash`
   - Confirm several shipped personas still read as intentional retro console-style sprites in the live terminal scene.

2. **Colour-independent silhouette review (`SPRITE-02`)**
   - Run: `cargo run -- --debug --no-splash`
   - Inspect multiple regular personas and confirm their outlines/accessories remain distinguishable without leaning only on palette differences.

3. **7x7 live composition review (`SPRITE-06`)**
   - Run: `cargo run -- --debug --no-splash`
   - Watch tint, fade, label, and bubble behavior and confirm there is no clipping, misalignment, or palette-flattening regression.

4. **Easter egg recognizability (`SPRITE-07`)**
   - Run: `cargo run -- --debug --no-splash`
   - Observe at least one Easter egg sprite and confirm it reads as an intentional hidden-delight reference.

---

### Summary

Phase 7 now has a real verification artifact instead of summary-only claims. The current repo state proves the 7x7 roster, pose tables, blink tables, walk tables, 7x7 render math, and Easter egg assignment path directly from shipped code plus passing automated commands.

What remains is explicit and narrow: four requirements still need human judgment in Plan `09-02` because style, silhouette readability without colour, live terminal composition, and Easter egg recognizability are subjective. The manual evidence placeholders above are the only missing inputs for Phase 7 closeout, and nothing in this report depends on Phase 10 walking/live-session proof.

---

_Verified: 2026-03-14T17:24:05Z_
_Verifier: Codex (Phase 09 Plan 02 Task 1 execution)_
