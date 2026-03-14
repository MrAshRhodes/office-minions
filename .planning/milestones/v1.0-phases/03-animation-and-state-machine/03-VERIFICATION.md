---
phase: 03-animation-and-state-machine
verified: 2026-03-13T08:00:00Z
status: human_needed
score: 4/4 must-haves verified
re_verification: false
human_verification:
  - test: "Run `cargo run` in the project root and wait for the splash screen to transition to the office view (~0.75s)"
    expected: "Three demo agents appear at desks cycling through Idle, Working, and Waiting states. Idle agents have sleepy '-' eyes and relaxed arm pose. Working agents have focused dot eyes and arms-forward pose. Waiting agents have wide 'o' eyes and asymmetric pose."
    why_human: "Visual pose distinctness requires eyeball confirmation — a test can verify cell diffs but not perceptual clarity."
  - test: "While watching the office view, wait up to 15 seconds for an agent to change state"
    expected: "A speech bubble appears above (or below for top-row agents) the agent with a short playful phrase like 'hacking away!' or 'hmm, let me think...'. The bubble has a box-drawing frame (corners and sides) and a pointed tail connecting it to the agent."
    why_human: "Real-time bubble rendering and visual correctness of adaptive above/below positioning requires live observation."
  - test: "After a speech bubble appears, wait 3-4 seconds without pressing anything"
    expected: "The bubble disappears automatically after approximately 3.5 seconds."
    why_human: "Timer duration feel requires human judgement — automated tests verify the tick count but not the subjective feel."
  - test: "Watch multiple agents over 30 seconds and note blink timing"
    expected: "Agents blink briefly (eyes close for about 0.1s) roughly once every 4 seconds. Different agents blink at different times — they are not synchronised."
    why_human: "Perceptual quality of blink stagger and duration requires human observation."
  - test: "Press `q` to exit"
    expected: "Clean terminal restoration with no raw mode residue."
    why_human: "Terminal cleanup correctness is a prior-phase concern but confirming it still works after Phase 3 changes requires a live run."
---

# Phase 3: Animation and State Machine Verification Report

**Phase Goal:** Agents come alive — activity-mapped sprite poses and speech bubbles respond to state transitions, validated against mock events before any file I/O is introduced
**Verified:** 2026-03-13T08:00:00Z
**Status:** human_needed
**Re-verification:** No — initial verification

## Goal Achievement

### Observable Truths

| # | Truth | Status | Evidence |
|---|-------|--------|----------|
| 1 | Agents display visually distinct poses for at least three states: typing/working, reading/thinking, and idle/waiting | VERIFIED | `POSES[6][3]` exists in `src/render/sprites.rs` at line 895. Each persona has 3 sprite variants with distinct eye constants (`EYE_IDLE="-"`, `EYE_WORKING="·"`, `EYE_WAITING="o"`) and distinct body rows. `test_poses_distinct` asserts each pose pair differs in at least 2 cells across all 6 personas. Test passes. |
| 2 | When an agent changes state, a speech bubble appears showing human-readable activity text | VERIFIED | `render_speech_bubble()` exists in `src/render/office.rs` line 516. It is called from `render_agents()` when `agent.bubble_text.is_some() && agent.bubble_ticks > 0`. `advance_mock_events()` sets `bubble_text` and resets `bubble_ticks = BUBBLE_TICKS` on every state transition. `test_bubble_text_above_sprite` and `test_bubble_renders_frame` both pass. |
| 3 | Speech bubbles disappear automatically after 3-4 seconds without user interaction | VERIFIED | `tick()` in `src/app.rs` line 331 decrements `bubble_ticks` each 100ms tick and sets `bubble_text = None` when it reaches 0. `BUBBLE_TICKS = 35` (35 × 100ms = 3.5s). `test_bubble_timer_countdown` and `test_bubble_auto_clear` both pass. |
| 4 | State transitions are driven by an explicit FSM — agents move through Idle, Working, and Waiting states in response to events | VERIFIED | `ToolActivity` enum in `src/app.rs` line 52 implements `to_status()` and `pose_index()`. `advance_mock_events()` at line 288 cycles agents through a 110-tick Idle/Reading/Coding/Running/Waiting/Coding sequence, updating `activity`, `status`, `bubble_text`, and `bubble_ticks` atomically on each transition. `test_mock_event_cycle` and `test_activity_to_status` both pass. |

**Score:** 4/4 truths verified (automated)

### Required Artifacts

| Artifact | Expected | Status | Details |
|----------|----------|--------|---------|
| `src/app.rs` | ToolActivity enum, FSM fields on AgentState, tick_counter, bubble timer, blink logic, advance_mock_events | VERIFIED | Contains `ToolActivity` (line 52), `AgentState` with all 8 fields (lines 89-109), `BUBBLE_TICKS` (line 23), `blink_offset_from_name()` (line 152), `tick_counter` on `App` (line 197), `bubble_ticks` countdown in `tick()` (line 331), `advance_mock_events()` gated `#[cfg(debug_assertions)]` (line 288). |
| `src/render/sprites.rs` | POSES[6][3] and BLINK_POSES[6][3] const arrays, pose_sprite() helper | VERIFIED | `POSES` at line 895, `BLINK_POSES` at line 922 (via `blink_sprite!()` macro at line 910), `pose_sprite()` at line 964. Old `PERSONAS` array removed — only mention is a comment noting its replacement (line 11). |
| `src/render/office.rs` | render_speech_bubble() with box-drawing frame, adaptive above/below, truncation | VERIFIED | `render_speech_bubble()` at line 516. Adaptive logic at line 547 (`render_above` check). Truncation at line 529. Box-drawing chars for frame: `\u{250C}`, `\u{2510}`, `\u{2500}`, `\u{2502}`. Tail chars `\u{25BC}` (above) and `\u{25B2}` (below). |
| `tests/app_tests.rs` | FSM transition tests, activity-to-status, blink tests, bubble timer tests, mock event cycle | VERIFIED | 30 tests pass. Includes: `test_activity_to_status`, `test_pose_index_range`, `test_fsm_status_sync`, `test_blink_offset_range`, `test_blink_offset_deterministic`, `test_blink_cycle_activates`, `test_blink_offset_staggers_agents`, `test_blink_only_in_office_state`, `test_bubble_timer_countdown`, `test_bubble_auto_clear`, `test_mock_event_cycle`, `test_bubble_reset_on_activity_change`, `test_phrase_idle_returns_none`, `test_phrase_selection_varies`. |
| `tests/render_tests.rs` | Bubble frame rendering, text presence, truncation, wall non-corruption, tail char | VERIFIED | 36 tests pass. Includes: `test_bubble_renders_frame`, `test_bubble_text_above_sprite`, `test_bubble_truncation`, `test_bubble_no_wall_corruption`, `test_bubble_tail_char`, `test_bubble_not_rendered_when_ticks_zero`, `test_pose_count`, `test_blink_pose_count`, `test_poses_distinct`, `test_blink_pose_differs`, `test_pose_sprite_helper`. |

### Key Link Verification

| From | To | Via | Status | Details |
|------|----|-----|--------|---------|
| `src/app.rs` | `src/render/sprites.rs` | `ToolActivity::pose_index()` selects `POSES[persona][pose]` | WIRED | `render_agents()` calls `agent.activity.pose_index()` (line 463 of office.rs) and passes result to `pose_sprite()`. `pose_index()` implemented in app.rs line 78. |
| `src/render/office.rs` | `src/render/sprites.rs` | `render_agents()` calls `pose_sprite(persona, pose, is_blinking)` | WIRED | Direct call at office.rs line 465: `sprites::pose_sprite(agent.persona, pose, agent.is_blinking)`. |
| `src/app.rs` | `src/app.rs` | `tick()` advances blink cycle using `tick_counter` + `blink_offset` | WIRED | `blink_phase = self.tick_counter.wrapping_add(agent.blink_offset)` then `agent.is_blinking = blink_phase % 40 == 0` at app.rs line 338-339. `tick_counter` incremented at line 341. |
| `src/render/office.rs` | `src/app.rs` | `render_agents()` checks `agent.bubble_text` + `bubble_ticks` to call `render_speech_bubble()` | WIRED | office.rs lines 475-482: `if let Some(text) = &agent.bubble_text { if agent.bubble_ticks > 0 { render_speech_bubble(...) } }`. Both fields checked. |
| `src/app.rs` | `src/app.rs` | `tick()` decrements `bubble_ticks`, clears `bubble_text` at 0 | WIRED | app.rs lines 331-335: `agent.bubble_ticks -= 1; if agent.bubble_ticks == 0 { agent.bubble_text = None; }`. |
| `src/app.rs` | `src/app.rs` | `advance_mock_events()` sets `activity` + `bubble_text` + resets `bubble_ticks` | WIRED | app.rs lines 288-315: function exists under `#[cfg(debug_assertions)]`, called from `tick()` at line 345, sets `agent.activity`, `agent.status`, `agent.bubble_text = Some(phrase)`, `agent.bubble_ticks = BUBBLE_TICKS` on transition. |

### Requirements Coverage

| Requirement | Source Plan | Description | Status | Evidence |
|-------------|-------------|-------------|--------|----------|
| ANIM-01 | 03-01-PLAN | Agent state machine with Idle, Working, and Waiting states | SATISFIED | `ToolActivity` FSM with `to_status()` mapping implemented. `AgentState` carries `activity` and `status` fields kept in sync. `advance_mock_events()` drives transitions. All FSM tests pass. |
| ANIM-02 | 03-01-PLAN | Activity-mapped sprite poses — distinct visual for typing, reading, thinking, idle, waiting | SATISFIED | `POSES[6][3]` provides 3 visually distinct poses per persona. `pose_sprite()` selects by `activity.pose_index()`. `render_agents()` uses pose-indexed sprites. `test_poses_distinct` passes. |
| ANIM-03 | 03-02-PLAN | Speech bubbles appear on activity change showing current tool | SATISFIED | `render_speech_bubble()` renders box-framed bubbles with activity-derived phrases. Bubbles appear when `advance_mock_events()` triggers an activity change. `test_bubble_renders_frame` and `test_bubble_text_above_sprite` pass. |
| ANIM-04 | 03-02-PLAN | Speech bubbles are transient — appear for 3-4 seconds then fade | SATISFIED | `BUBBLE_TICKS = 35` (3.5s at 10Hz). `tick()` decrements and clears at 0. `test_bubble_auto_clear` confirms text set to None when ticks reach 0. |

No orphaned requirements — all four ANIM requirements (ANIM-01 through ANIM-04) are claimed by Phase 3 plans and satisfied.

### Anti-Patterns Found

| File | Line | Pattern | Severity | Impact |
|------|------|---------|----------|--------|
| — | — | — | — | No TODO/FIXME/placeholder comments or stub implementations found in any Phase 3 modified file |

Scan performed on: `src/app.rs`, `src/render/sprites.rs`, `src/render/office.rs`, `tests/app_tests.rs`, `tests/render_tests.rs`.

### Human Verification Required

All automated checks pass (66/66 tests, clippy clean). The following items require a live `cargo run` session to confirm:

#### 1. Visually distinct agent poses

**Test:** Run `cargo run`. After the splash screen, observe the 3 demo agents at their desks.
**Expected:** Idle agent has sleepy "-" eyes and relaxed arms (UPPER blocks at shoulder edges). Working agent has focused "·" eyes and wide arms (FULL blocks at all 5 shoulder positions). Waiting agent has wide "o" eyes and an asymmetric pose.
**Why human:** Cell-difference counts are verified by tests, but perceptual clarity — whether the poses actually look distinct to a human — cannot be determined programmatically.

#### 2. Speech bubbles appear with correct visual design

**Test:** Watch the office view for 10-15 seconds until an agent changes state.
**Expected:** A speech bubble appears above the agent (or below for top-row agents) with a box-drawing frame (corners ┌┐, sides │, top ─), playful text like "hacking away!" or "hmm, let me think...", and a pointed tail (▼ or ▲) connecting it to the agent.
**Why human:** The adaptive above/below positioning and visual coherence of the complete bubble design cannot be confirmed from buffer tests alone.

#### 3. Speech bubbles disappear automatically after ~3.5 seconds

**Test:** Note when a bubble appears and wait without pressing anything.
**Expected:** The bubble fades away after approximately 3-4 seconds.
**Why human:** The subjective feel of timing (not too fast, not too long) requires a human to judge.

#### 4. Blink cycle — staggered, brief, natural

**Test:** Watch agents over 30+ seconds.
**Expected:** Each agent occasionally blinks (eyes briefly show "─" for about 0.1s). Agents do not all blink simultaneously; their blinks are offset from each other.
**Why human:** Perceptual quality of blink frequency and stagger requires live observation.

### Gaps Summary

No gaps found. All four observable truths are verified, all five required artifacts are substantive and wired, all six key links are confirmed, all four requirements are satisfied, and no anti-patterns were detected.

The only open items are human visual confirmations that the animation system looks correct in a live terminal. These are inherent to UI work and cannot be resolved programmatically.

---

## Test Run Summary

```
cargo test: 66 tests total, 66 passed, 0 failed
  - app_tests:    30 passed
  - render_tests: 36 passed
cargo clippy -- -D warnings: clean (0 warnings)
```

---

_Verified: 2026-03-13T08:00:00Z_
_Verifier: Claude (gsd-verifier)_
