# Phase 10: Walking Verification and Live Proof - Research

**Researched:** 2026-03-14
**Domain:** verification-gap closure, walking evidence assembly, live filtered-session proof
**Confidence:** HIGH

## Summary

Phase 10 is not a new walking implementation phase. Phase 8 already appears implemented in the shipped code and is backed by targeted automated tests in `tests/render_tests.rs`, `tests/app_tests.rs`, and `tests/agent_lifecycle_tests.rs`. The audit gap exists because that evidence was never assembled into `.planning/phases/08-walking-animations/08-VERIFICATION.md`, and because the only recorded human approval for walking was done in `--debug` mode rather than from real filtered session data.

As of 2026-03-14, the planner should assume four likely deliverables:

1. `.planning/phases/08-walking-animations/08-VERIFICATION.md`
2. One archived live-proof artifact for the real filtered office flow in the Phase 10 directory
3. A narrow audit/trace refresh after the new verification and live proof exist
4. An honest manual-check record that covers what automation cannot prove in a terminal animation

This phase should be planned as verification-first closure with a small proof-hardening budget. The likely success path is:

1. Inventory current Phase 8 proof against `WALK-01` through `WALK-05`
2. Add only the narrowest missing proof if the current evidence is weak or stale
3. Produce `08-VERIFICATION.md`
4. Capture and archive a non-debug filtered-session run that proves filters, walking, and moving overlays together
5. Refresh the milestone trace so the archive chain is honest

The planner should not treat this as a chance to redesign walking behavior, expand the renderer, or chase unrelated watcher-test debt.

---

## Phase Boundary

Phase 10 closes the remaining v1.1 audit gap for walking and the live filtered-office flow. It should answer two questions:

1. Do the current Phase 8 outcomes actually satisfy `WALK-01` through `WALK-05`, and where is the proof?
2. Is there archived evidence of the real filtered-session experience outside debug mode, including movement and attached overlays?

It should not:

- re-implement Phase 8 unless verification exposes a real mismatch
- absorb general Nyquist cleanup for older phases beyond what traceability needs
- treat the Phase 8 summaries as primary proof
- claim a live proof from `--debug`
- broaden into full milestone re-archive work before the missing Phase 8 artifact exists

The key scope rule is the same one that made Phase 9 successful: assemble proof first, repair only what the proof audit proves is weak.

---

## Requirement Gap Map

| Requirement / Flow | Strong proof already present | Gap still open | Planning implication |
|--------------------|------------------------------|----------------|----------------------|
| `WALK-01` | `src/app.rs` contains `sync_walking_targets()`, `plan_route()`, and desk/activity target routing over `OfficeMap`; tests `walking_route_created_on_state_change` and `walking_reroute_after_stability_window` support route creation/reroute behavior | No phase-level verification report; no archived live proof on real filtered session data | Likely mostly documentation assembly plus one live filtered walkthrough that shows real state changes causing visible travel |
| `WALK-02` | `OfficeMap::neighbors()` is cardinal-only; `WALK_TICKS_PER_CELL = 3`; tests `office_map_neighbors_cardinal_only` and `walking_advances_every_three_ticks` support geometry and cadence | Human readability in a real terminal remains unarchived; current approval came from debug mode only | Plan a blocking manual checkpoint for motion smoothness/readability in non-debug mode; do not overclaim automation as sufficient |
| `WALK-03` | `src/render/office.rs` derives `OfficeMap::from_layout()` from current furniture/layout constants; tests `office_map_blocks_furniture_cells` and `office_map_anchors_walkable` are strong direct proof | Missing only the phase-level artifact that ties the layout seam to the requirement | This should be the least risky row: likely verification assembly only |
| `WALK-04` | `walk_anchor` is now the render source; tests `moving_agent_renders_at_walk_anchor`, `moving_bubble_and_label_follow_anchor`, and `fade_out_from_walk_position` support moving render and overlay attachment | No `08-VERIFICATION.md`; no archived proof showing moving overlays on real filtered sessions outside debug mode | Expect a combined automated/manual evidence row and likely the strongest dependence on the live proof artifact |
| `WALK-05` | `advance_walking()` suppresses blink while moving; tests `walking_uses_walk_sprite_and_no_blink` and `blink_resumes_after_walk_completion` support the behavior | Missing verification artifact and live observation that the effect still reads cleanly during real-session walking | Likely documentation assembly plus manual note in the live run |
| Live filtered office flow | Phase 6 already verifies filter behavior and Phase 8 already verifies walking logic in isolation; `main.rs`, `src/app.rs`, `src/jsonl.rs`, and `src/render/office.rs` show the integration seam is present | No archived proof combines default/current-dir filtering, real session admission, walking motion, bubble/label attachment, and non-debug runtime behavior | The planner should treat this as a first-class flow artifact, not as a footnote inside `08-VERIFICATION.md` |

The audit already identifies the live filtered office scene as the cross-phase blocker. Phase 10 should therefore plan at both levels:

1. requirement-by-requirement Phase 8 verification
2. one integrated filtered-session proof that spans Phase 6 -> Phase 8

---

## Concrete Proof Sources Already Present

These are the strongest sources to reuse instead of re-deriving from scratch.

### Source artifacts

- `src/app.rs`
  - `WalkState`
  - `desk_slot`, `walk_anchor`, and `preferred_activity_pad` on `AgentState`
  - `plan_route()`, `sync_walking_targets()`, `advance_walking()`, and reroute logic
  - filter admission guard in `handle_fs_event()`
- `src/render/office.rs`
  - `OfficeMap::from_layout()`
  - `desk_anchor()`, `activity_pads()`, `anchor_to_sprite_origin()`, `anchor_to_label_row()`
  - render path that uses `walk_anchor` plus moving label/bubble clamping
- `src/main.rs`
  - real CLI path into filtered non-debug runs via default cwd filter or `--project-dir`
- `tests/render_tests.rs`
  - `office_map_blocks_furniture_cells`
  - `office_map_anchors_walkable`
  - `office_map_neighbors_cardinal_only`
  - `moving_agent_renders_at_walk_anchor`
  - `moving_bubble_and_label_follow_anchor`
  - `walking_uses_walk_sprite_and_no_blink`
- `tests/app_tests.rs`
  - `walking_advances_every_three_ticks`
  - `blink_resumes_after_walk_completion`
- `tests/agent_lifecycle_tests.rs`
  - `walking_route_created_on_state_change`
  - `walking_reroute_after_stability_window`
  - `fade_out_from_walk_position`

### Historical planning artifacts

- `08-01-SUMMARY.md` explains the geometry seam and canonical blocker coverage
- `08-02-SUMMARY.md` explains the app-state routing model, cadence, and blink suppression
- `08-03-SUMMARY.md` explains the anchor-render shift and the debug-only human approval
- `06-VERIFICATION.md` is the strongest existing template for filter-related verification structure
- `07-VERIFICATION.md` and `09-VERIFICATION.md` show the repo’s current gap-closure style and traceability tone

These summaries are lineage only. They are useful provenance, but they are not the verification artifact the audit needs now.

### Current command baseline worth carrying forward

The milestone audit already records the narrow command set that matters here:

```bash
cargo build
cargo test --test render_tests --test app_tests --test agent_lifecycle_tests
```

That is the right baseline for Phase 10 planning. Full `cargo test` is not the right gate because `tests/watcher_tests.rs` still has unrelated timeout failures recorded as deferred debt.

---

## Likely Missing Proof That Must Be Regenerated

### 1. The missing phase-level verification artifact

The explicit audit blocker remains `.planning/phases/08-walking-animations/08-VERIFICATION.md`. Even if no code changes are required, this file must exist and must map every `WALK-*` requirement to concrete code, tests, and manual evidence.

### 2. Archived non-debug filtered-session proof

Phase 8's prior live approval happened with:

```bash
cargo run -- --debug --no-splash
```

That proves the renderer is readable in a demo scene, but it does not prove the milestone flow the audit cares about:

- real JSONL-driven session admission
- current-dir or explicit-path filtering
- filtered sessions not matching the path being excluded
- walking triggered by real activity changes
- speech bubbles and labels staying attached during movement in the real filtered scene

Phase 10 therefore needs one archived proof artifact from a normal run, not a demo run.

### 3. Honest manual evidence for what automation cannot prove

Automation is strong for route planning, collision coverage, cadence math, and anchor rendering. It is weaker for:

- motion readability in a real terminal
- whether walking still reads clearly once real session timing replaces the debug cadence
- whether bubble/label attachment remains visually legible when the live office scene is filtered and dynamic
- whether the filtered live scene is convincing enough for archive evidence rather than just technically correct

The planner should assume a blocking manual checkpoint rather than pretending the automated test suite closes those claims.

### 4. Audit trace refresh after proof lands

Once `08-VERIFICATION.md` and the live proof artifact exist, at least one traceability document will need a narrow refresh. The most likely targets are:

- `.planning/milestones/v1.1-MILESTONE-AUDIT.md`
- possibly `.planning/ROADMAP.md` or `.planning/REQUIREMENTS.md` if the phase is fully closed during execution

This refresh should be narrow and evidence-driven, not a narrative rewrite.

---

## Verifying Real Filtered-Session Proof Outside Debug Mode

This is the most important planning-specific question for Phase 10.

The live proof must come from a normal app run driven by real Claude JSONL files. The planner should assume the operator will need a small reproducible setup, not a new product feature.

### Recommended proof setup

1. Create or use at least one real Claude Code session whose `cwd` is this repo.
2. Create or keep at least one control session in a different repo/path so filter exclusion can be observed.
3. Run from this repo root with either the default filter or an explicit path:

```bash
cargo run -- --no-splash
```

or

```bash
cargo run -- --no-splash --project-dir "$(pwd)"
```

4. Trigger real activity changes in the matching session so the agent walks between desk and activity pads.
5. Observe at least one moving speech bubble and one moving label in the filtered office scene.
6. Confirm the out-of-scope session does not appear until `--all` is used.

### What the archived proof should capture

At minimum, the archived artifact should record:

- exact command used
- whether the run used default cwd filtering or `--project-dir`
- the existence of at least one matching real session and one non-matching control session
- the observed filtered result before/after activity changes
- evidence that walking occurred in the filtered scene
- evidence that labels/bubbles stayed attached during movement
- evidence that the proof was not done in `--debug`

### Recommended artifact shape

Do not invent a recording subsystem. A simple archived proof package is enough:

1. one markdown proof note in the Phase 10 directory
2. one referenced capture asset if practical (screenshot, terminal recording, or transcript)
3. explicit reviewer observations and date

If no capture asset is practical, the markdown note must still be precise enough to be auditable: command, environment, live-session setup, observations, and reviewer sign-off.

### Why this should stay manual-first

The repo does not already contain an automated harness for end-to-end real-session TUI verification, and building one in Phase 10 would be implementation churn disguised as verification. The right move is a narrow manual proof with clear setup steps and honest limits.

---

## Overclaim Signals To Plan Around

Several current docs are cleaner than the proof record:

- `ROADMAP.md` and `REQUIREMENTS.md` previously moved walking to complete before the phase-level verification existed
- `08-03-SUMMARY.md` says walking readability was approved, but the approval was explicitly in debug mode
- the milestone audit is explicit that Phase 6 manual filter proof and Phase 8 debug approval do not add up to one archive-ready live proof
- `08-VALIDATION.md` still assumes full-suite green before final verification, but the repo state still carries unrelated watcher test timeouts

Planning implication:

- do not write `08-VERIFICATION.md` as if the live filtered proof already exists
- do not use `cargo test` full-suite success as a prerequisite unless the unrelated watcher debt is separately resolved
- do not cite Phase 8 summaries as final evidence rows
- do not collapse Phase 6 filter proof and Phase 8 walking proof into separate manual notes; the audit needs one combined artifact

---

## Standard Stack

### Core

| Tool | Use in Phase 10 | Why |
|------|-----------------|-----|
| `cargo build` | Compile sanity before verification sign-off | Fast baseline check that current code still builds |
| `cargo test --test render_tests --test app_tests --test agent_lifecycle_tests` | Narrow automated proof for walking/render/lifecycle behavior | Matches the strongest existing evidence and avoids unrelated watcher failures |
| `cargo run -- --no-splash` | Real default-filter live proof | Exercises the actual current-dir filter path in non-debug mode |
| `cargo run -- --no-splash --project-dir "$(pwd)"` | Explicit-path live proof variant if default cwd needs to be made unambiguous in the evidence note | Useful when the proof artifact should show the filter path explicitly |
| Markdown planning artifacts | `08-VERIFICATION.md`, live proof note, audit refresh | The phase exists to restore the archive evidence chain |

### Supporting

| Tool | Use in Phase 10 | When to Use |
|------|-----------------|-------------|
| `rg` / code inspection | Requirement-to-code and requirement-to-test mapping | Always |
| Existing verification reports | Structural template for report shape and tone | Always |
| `cargo run -- --all --no-splash` | Negative-control comparison for the live flow | Only if the proof note needs an explicit cross-check that non-matching sessions appear in all-project mode |

No new crates should be required. If any code changes are needed, they should be narrow proof-hardening tests or tiny bug fixes directly tied to a discovered `WALK-*` verification gap.

---

## Architecture Patterns

### Pattern 1: Build Phase 8 verification from evidence classes, not summaries

Use three evidence classes for every `WALK-*` row:

1. automated proof
2. code-link proof
3. manual/live proof

The plan summaries are lineage only. They should explain provenance, not serve as the evidence row themselves.

### Pattern 2: Reuse the Phase 6 / Phase 7 verification report shape

The cleanest report structure already exists in:

- `06-VERIFICATION.md`
- `07-VERIFICATION.md`
- `09-VERIFICATION.md`

Phase 10 should mirror that style for `08-VERIFICATION.md`:

- Goal Achievement
- Observable Truths
- Required Artifacts
- Key Link Verification
- Requirements Coverage
- Test Coverage
- Human Verification Record
- Summary

That report shape is already audit-friendly and matches the repo’s current closure pattern.

### Pattern 3: Separate proof assembly from proof repair

Do not plan the entire phase as if code changes are guaranteed. A better sequence is:

1. inventory current walking proof
2. mark any weak rows
3. repair only the weak proof or weak behavior
4. write `08-VERIFICATION.md`
5. capture the live filtered proof
6. refresh audit traceability

This keeps the phase lean if the current implementation is already sufficient.

### Pattern 4: Treat the live filtered scene as a dedicated artifact

Do not bury the cross-phase proof inside a single sentence in `08-VERIFICATION.md`. The audit gap is specifically about a missing live filtered-office proof, so the plan should reserve one dedicated artifact for it.

That artifact should explicitly bridge:

- Phase 6 filter behavior
- Phase 8 walking behavior
- live JSONL session input
- moving overlay behavior

### Pattern 5: Use current production commands only

The manual proof should use the commands that represent the shipped experience now:

- non-debug run for the real proof
- optional `--all` comparison run

The old debug demo remains useful as a fallback or comparison tool, but it should not be the sign-off artifact.

### Pattern 6: Keep trace refresh narrow and evidence-led

Once the missing proof exists, the audit refresh should update only what changed:

- the missing Phase 8 verification status
- the live filtered-flow gap
- any trace table rows that still mark `WALK-*` as orphaned

Do not rewrite milestone history more broadly than necessary.

---

## Don't Hand-Roll

- Do not invent a new verification document format.
- Do not rebuild walking or pathfinding architecture unless verification exposes a real defect.
- Do not build a custom automated TUI recording or session simulator just to avoid a manual checkpoint.
- Do not rely on summary frontmatter as proof.
- Do not make the phase depend on unrelated watcher-test cleanup.
- Do not turn the live proof into a generic screenshot project; keep it to one auditable artifact.

---

## Common Pitfalls

### Pitfall 1: Treating debug approval as live proof

This is the exact audit failure Phase 10 exists to correct. `--debug` proves demo readability, not real filtered-session behavior.

### Pitfall 2: Splitting filter proof and walking proof into separate manual notes

The remaining blocker is the combined flow. Phase 10 needs one archived proof that shows the filter and the walking renderer working together.

### Pitfall 3: Letting unrelated watcher failures control the phase gate

The repo already records `tests/watcher_tests.rs` timeouts as deferred and unrelated. Phase 10 should use the targeted walking/render/lifecycle suite unless a real walking bug points elsewhere.

### Pitfall 4: Overstating what automation proves

Automation strongly proves pathfinding, anchor updates, and blink suppression logic. It does not fully prove motion readability or visual attachment quality in a live terminal scene.

### Pitfall 5: Rewriting Phase 8 behavior instead of proving it

If current tests and live checks pass, the phase should end with proof assembly and trace updates, not extra implementation churn.

### Pitfall 6: Failing to record control-session exclusion

A filtered live run is stronger if it includes at least one non-matching session that stays absent until `--all` is used. Without that, the proof is weaker on the integration seam the audit called out.

---

## Code Examples

### Recommended automated baseline

```bash
cargo build
cargo test --test render_tests --test app_tests --test agent_lifecycle_tests
```

### Recommended real proof entry points

```bash
cargo run -- --no-splash
```

```bash
cargo run -- --no-splash --project-dir "$(pwd)"
```

### Optional comparison run

```bash
cargo run -- --all --no-splash
```

### Suggested `08-VERIFICATION.md` evidence row shape

```md
| Requirement | Status | Automated Evidence | Code Evidence | Manual Evidence |
|-------------|--------|--------------------|---------------|-----------------|
| WALK-04 | SATISFIED | `moving_agent_renders_at_walk_anchor`, `moving_bubble_and_label_follow_anchor`, `fade_out_from_walk_position` | `src/render/office.rs` anchor render path + `src/app.rs` `walk_anchor` state | Live filtered-session proof confirmed labels/bubbles stayed attached during movement outside debug mode |
```

### Suggested Phase 10 split

```text
10-01: Audit current walking proof, repair any narrow evidence gaps, draft 08-VERIFICATION matrix
10-02: Capture blocking non-debug filtered live proof, finalize 08-VERIFICATION, refresh milestone trace
```

One plan may be enough if the live proof setup is straightforward and no proof-hardening is needed, but two plans is the safer assumption because the manual live checkpoint is likely to block completion.

---

## Validation Architecture

`10-VALIDATION.md` should validate the work of Phase 10 itself, not re-implement Phase 8 validation from scratch.

### Phase 10 outputs to validate

1. `.planning/phases/08-walking-animations/08-VERIFICATION.md` exists and is complete
2. every `WALK-*` requirement has direct evidence links, not summary-only claims
3. one archived live filtered-session proof exists and explicitly records non-debug execution
4. any weak proof discovered during verification was repaired narrowly and rerun
5. audit-facing traceability was refreshed after the missing artifacts landed

### Evidence layers

| Layer | Purpose | Expected Phase 10 artifact |
|------|---------|----------------------------|
| Automated commands | Prove current code behavior still matches walking requirements | command results summarized in `08-VERIFICATION.md` |
| Code inspection | Tie `WALK-*` rows to exact source artifacts and tests | evidence tables in `08-VERIFICATION.md` |
| Human live checkpoint | Cover readability and real filtered-session behavior | live proof note plus manual section in `08-VERIFICATION.md` |
| Phase validation | Prove Phase 10 itself was executed rigorously | `10-VALIDATION.md` |

### Good `10-VALIDATION.md` shape

- Test Infrastructure
- Sampling Rate
- Per-Task Verification Map
- Manual-Only Verifications
- Validation Sign-Off

### Recommended manual-only checks for Phase 10

1. Confirm real filtered-session walking occurs outside debug mode.
2. Confirm at least one non-matching session is excluded from the filtered scene.
3. Confirm labels and speech bubbles stay attached and readable during movement in the live filtered run.
4. Confirm the final archived proof artifact clearly states command, setup, and reviewer observations.

### Validation gate recommendation

Use the targeted walking/render/lifecycle suite as the automated gate. Do not require unrelated full-suite watcher stability unless that debt is intentionally pulled into scope.

---

## Planning Guidance

The planner should assume Phase 10 is mostly a proof-assembly and live-verification phase with a modest proof-hardening branch. The highest-value plan is the one that answers, quickly and honestly:

- which `WALK-*` requirements are already strongly proven
- which claims still need manual live evidence
- what is the minimum extra work needed to make the audit pass
- what artifact will archive the real filtered-office flow cleanly

The most likely success path is:

1. audit current source/tests against `WALK-01` through `WALK-05`
2. tighten evidence only where necessary
3. create `08-VERIFICATION.md`
4. archive one real filtered live proof outside debug mode
5. refresh the milestone audit so the remaining v1.1 gap is actually closed

If the planner keeps that scope discipline, Phase 10 should be short, evidence-heavy, and low-churn.
