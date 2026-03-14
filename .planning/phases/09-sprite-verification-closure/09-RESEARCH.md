# Phase 9: Sprite Verification Closure - Research

**Researched:** 2026-03-14
**Domain:** verification-gap closure, Rust test evidence, terminal sprite visual QA
**Confidence:** HIGH

## Summary

Phase 9 is not a new sprite implementation phase. Phase 7 already appears implemented, and the strongest current evidence is in the codebase itself: `src/render/sprites.rs`, `src/render/office.rs`, `src/app.rs`, and `tests/render_tests.rs`, plus the Phase 7 summaries. The audit gap exists because that evidence was never assembled into `.planning/phases/07-sprite-redesign/07-VERIFICATION.md`, and because a few requirements still rely on subjective visual claims that are not fully backed by the current automated tests.

As of 2026-03-14, the two most relevant automated suites are green from repo root:

```bash
cargo test --lib
cargo test --test render_tests
```

That means Phase 9 should be planned as a verification-first closure phase with a small repair budget, not as a broad rework of sprite art. The planner should assume three kinds of work:

1. Build a requirement-by-requirement evidence matrix for `SPRITE-01` through `SPRITE-07`
2. Add or regenerate missing proof where the current evidence is too weak
3. Produce the missing phase-level verification artifact and refresh traceability docs

The likely primary deliverable is `.planning/phases/07-sprite-redesign/07-VERIFICATION.md`. The likely secondary deliverables are `.planning/phases/09-sprite-verification-closure/09-VALIDATION.md` and whatever traceability updates are needed after the new verification exists.

---

## Phase Boundary

Phase 9 closes the audit gap for Phase 7. It should answer: "Do the current Phase 7 outcomes actually satisfy `SPRITE-01` through `SPRITE-07`, and where is the proof?"

It should not:

- redesign sprites again unless the verification work proves a real mismatch
- absorb Phase 10's walking/live-session proof work
- treat Phase 7 summaries as sufficient evidence on their own
- build a new verification framework from scratch when Phase 6 already provides the right report shape

The planner should keep the scope centered on the current head state of the repo, because that is what the milestone audit must verify now.

---

## Requirement Gap Map

| Requirement | Strong proof already present | Gap still open | Planning implication |
|-------------|------------------------------|----------------|----------------------|
| `SPRITE-01` | `src/render/sprites.rs` defines `SPRITE_DIM = 7`, `REGULAR_PERSONA_COUNT = 30`, `EASTER_EGG_COUNT = 10`, `TOTAL_PERSONA_COUNT = 40`, and `POSES`/`BLINK_POSES`/`WALK_POSES`; tests `test_sprite_type_dimensions`, `test_all_personas_in_arrays`, `test_pose_count`, `test_blink_pose_count`, `test_sprite_7x7_coverage` all support the data shape | "32-bit game console style" is still a human visual claim, not an automated one | Plan for code-evidence plus a manual visual checkpoint; do not pretend automated tests alone prove the style requirement |
| `SPRITE-02` | `test_sprite_outline_not_empty`, `test_personas_visually_distinct`, and the authored/generated sprite definitions show strong variation across the roster | Current distinctness tests can pass because of colour differences, but the requirement says recognizable without colour; no archived manual silhouette proof exists | Expect either a better silhouette-oriented test or a manual verification method that explicitly ignores colour |
| `SPRITE-03` | `POSES` has 3 poses per persona; `ToolActivity::pose_index()` still maps into them; `test_pose_count`, `test_poses_distinct`, and `test_sprites_poses_distinct` are good support | Missing only the phase-level verification report tying these tests to the requirement | This is likely documentation assembly, not repair work |
| `SPRITE-04` | `BLINK_POSES` exists for all personas; `test_blink_pose_count`, `test_blink_pose_differs`, and `test_blink_macro_eye_positions` are strong direct proof | No phase-level verification artifact; no runtime note confirming blink readability in the terminal | Mostly documentation, with an optional short manual checkpoint |
| `SPRITE-05` | `WALK_POSES` exists for all personas; `walk_sprite()` is used by the renderer; `test_walk_sprite_dimensions` and `walking_uses_walk_sprite_and_no_blink` prove presence and runtime use | No direct proof that frame 0 and frame 1 are meaningfully distinct for every persona; no archived visual proof of walk-frame readability | Budget for at least one proof-hardening test or a deterministic manual review of walk-frame pairs |
| `SPRITE-06` | `src/render/office.rs` and `src/render/sprites.rs` contain the 7x7 layout/tint plumbing; `test_layout_constants_7x7`, `test_apply_status_tint_7x7`, `test_apply_status_tint_preserves_foreground_palette`, bubble tests, size-guard widget tests, and `test_full_office_render_7x7_multiple_agents` are strong support | Missing phase-level report and a concise integrated statement that desk fit, speech bubbles, labels, and tint behavior were rechecked together | Likely no code repair unless manual review finds a visible positioning problem |
| `SPRITE-07` | `REGULAR_PERSONA_COUNT` / `EASTER_EGG_COUNT` split exists; `next_persona()` uses a low-probability roll before the regular pool; `test_easter_egg_pool_bounds` proves reserved index coverage | No direct automated proof of the `~5%` threshold or one-time pool consumption semantics; no deterministic visual proof that Easter egg sprites are recognizable; debug-mode random appearance is too unreliable for verification | Expect targeted proof regeneration here, likely by adding tests and using deterministic inspection instead of waiting for a random live appearance |

---

## Concrete Proof Sources Already Present

These are the strongest sources Phase 9 should reuse instead of re-deriving from scratch:

### Source artifacts

- `src/render/sprites.rs`
  - sprite dimensions, persona counts, pose tables, blink tables, walk tables
  - late-roster and Easter egg generation logic
  - sprite-level invariant tests already colocated with the implementation
- `src/render/office.rs`
  - 7x7-aware desk/layout math
  - tint application path
  - speech-bubble and label placement behavior
- `src/app.rs`
  - regular/easter-egg pool split
  - low-probability Easter egg roll in `next_persona()`
- `tests/render_tests.rs`
  - render-path coverage for pose counts, distinctness, blink differences, full-office render, and 7x7 behavior

### Historical planning artifacts

- `07-01-SUMMARY.md` explains the 7x7 foundation and layout/tint updates
- `07-03-SUMMARY.md` explains the 40-persona roster and regular/easter-egg pool split
- `07-04-SUMMARY.md` records the final validation pass and human approval claim

These summaries are useful provenance, but they are not the verification artifact. Phase 9 should cite them as historical context only.

### Current test status worth carrying forward

Verified during this research pass on 2026-03-14:

```bash
cargo test --lib
cargo test --test render_tests
```

Both commands passed. That is important planning input: the phase begins from a stable proof base, not from a failing test suite.

---

## Likely Missing Proof That Must Be Regenerated

### 1. Phase-level verification report

The audit blocker is explicit: `.planning/phases/07-sprite-redesign/07-VERIFICATION.md` does not exist. Even if no code changes are required, this file must be created and must map every sprite requirement to concrete evidence.

### 2. Manual visual evidence for subjective requirements

The current code and tests do not fully prove:

- `SPRITE-01` "32-bit game console style"
- `SPRITE-02` recognizable silhouettes without colour
- `SPRITE-07` Easter egg recognizability

Those need a documented human checkpoint. The plan should treat that checkpoint as blocking, because these are the requirements most likely to reveal summary overclaim.

### 3. Stronger proof for weakly-covered behaviors

The current evidence around these behaviors is present but thin:

- walk-frame pair distinctness for every persona (`SPRITE-05`)
- low-probability Easter egg threshold and no-duplicate consumption behavior (`SPRITE-07`)
- silhouette distinctness independent of colour (`SPRITE-02`)

These are the most likely places where Phase 9 will need targeted tests or a small helper verification path.

---

## Overclaim Signals To Plan Around

There are several signs that the Phase 7 narrative is slightly cleaner than the actual proof record:

- `07-01-SUMMARY.md` says the new unit tests cover "all SPRITE requirement invariants", but that is too strong for the style/readability-heavy requirements.
- `07-03-SUMMARY.md` and `07-04-SUMMARY.md` read like the sprite verification closeout already happened, even though the actual verification artifact is missing and `07-VALIDATION.md` is still draft.
- `AgentState::persona_from_name()` still falls back to `sum % 6` when app-level pooled assignment is unavailable. That does not appear to break the main runtime path, but it is a real mismatch with the cleaner "30-regular-persona pool" narrative.

The planning implication is simple: Phase 9 should be willing to correct both proof gaps and narrow narrative/code mismatches if they materially weaken the verification story.

---

## Likely Repair Work If Summaries Overclaim

If verification finds the code does not support the claims strongly enough, the likely repair work is narrow and test-focused:

1. Add a silhouette-oriented test that compares occupancy/outline/accessory shape without relying on foreground colour values.
2. Add a walk-frame distinction test that proves `WALK_POSES[persona][0] != WALK_POSES[persona][1]` in a meaningful way across the roster.
3. Add or tighten `next_persona()` tests so `SPRITE-07` is backed by explicit proof for:
   - reserved Easter egg index range
   - one-time pool consumption
   - low-probability gate staying at `13/256 ≈ 5.1%`
4. Decide whether the `persona_from_name() % 6` fallback path should remain as an accepted test-only fallback or be brought into clearer alignment with the 30-persona story.
5. If human review fails, do the smallest sprite/template/tint correction needed and then rerun verification.

The planner should not assume repair work is guaranteed. The present codebase looks healthy. But these are the most credible places where a verification phase could uncover a real mismatch.

---

## Standard Stack

### Core

| Tool | Use in Phase 9 | Why |
|------|----------------|-----|
| `cargo test --lib` | Sprite/unit proof already colocated with implementation | Fastest automated evidence for core sprite invariants |
| `cargo test --test render_tests` | Render-path proof for 7x7 layout, blink, labels, bubbles, and multi-agent scene rendering | Strongest existing end-to-end sprite evidence short of live human review |
| `cargo run -- --debug --no-splash` | Human verification pass in a deterministic demo scene | Best existing live entry point for sprite review without needing real sessions |
| Markdown planning artifacts | `07-VERIFICATION.md`, `09-VALIDATION.md`, traceability updates | This phase exists to restore the audit chain |

### Supporting

| Tool | Use in Phase 9 | When to Use |
|------|----------------|-------------|
| `rg` / code inspection | Requirement-to-source mapping | Always |
| Existing Phase 6 verification report | Structural template for `07-VERIFICATION.md` | Always |

**No new crates should be required.** If Phase 9 needs code changes, they should be targeted tests or small proof helpers in the existing Rust test stack.

---

## Architecture Patterns

### Pattern 1: Build the report from evidence classes, not from summaries

Use three explicit evidence classes for every requirement:

1. automated proof
2. code-link proof
3. manual proof

Phase 7 summaries can explain provenance, but they should never be the primary evidence row in `07-VERIFICATION.md`.

### Pattern 2: Reuse the Phase 6 verification report shape

The right structure already exists in `.planning/phases/06-project-directory-filter/06-VERIFICATION.md`. Phase 9 should mirror that report shape for Phase 7:

- Goal Achievement
- Observable Truths
- Required Artifacts
- Key Link Verification
- Requirements Coverage
- Test Coverage
- Human Verification Required
- Summary

That structure is already audit-friendly and fits the gap the milestone audit called out.

### Pattern 3: Separate proof assembly from proof repair

Do not plan the whole phase as if code changes are certain. A better sequence is:

1. inventory current proof
2. mark weak requirements
3. repair only weak proof or weak behavior
4. generate `07-VERIFICATION.md`
5. refresh audit-facing docs

That keeps Phase 9 lean if the current implementation is already sufficient.

### Pattern 4: Use deterministic verification for Easter eggs

Do not rely on repeated debug reruns waiting for a 5% event. For `SPRITE-07`, verification should use deterministic source/test inspection:

- direct persona index coverage for `30..39`
- pool-state assertions
- optional targeted render/test helpers if recognizability needs manual review

Random appearance is acceptable as delight in production, but it is a poor verification mechanism.

### Pattern 5: Treat manual silhouette review as first-class

`SPRITE-02` is the requirement most likely to be under-proven. A planner should assume a blocking human checkpoint that explicitly checks silhouette/accessory readability without leaning on colour.

One important planning detail: the old draft `07-VALIDATION.md` mentions `--no-color`, but the current CLI does not expose such a flag. Phase 9 should not inherit that step blindly. The human review method must use the current app reality.

### Pattern 6: Keep Phase 9 scoped to the sprite half of the audit chain

Do not mix this phase with:

- live filtered-session walking proof
- Phase 8 verification rebuild
- general milestone archive cleanup

Phase 9 succeeds when the sprite requirements can be traced cleanly from requirements to verification artifact.

---

## Don't Hand-Roll

- Do not invent a new verification document format. Reuse the Phase 6 report structure.
- Do not rebuild sprite generation or replace the roster architecture just to make the verification cleaner.
- Do not add a screenshot/archive subsystem unless the human checkpoint truly needs it.
- Do not use summary frontmatter as a substitute for direct evidence.
- Do not broaden this into a full milestone re-audit until the Phase 7 verification artifact exists.

---

## Common Pitfalls

### Pitfall 1: Treating "implemented" as "verified"

That is the exact audit failure Phase 9 exists to correct. The code and summaries can both be true while the milestone is still unverifiable.

### Pitfall 2: Over-trusting colour-based distinctness tests

`SPRITE-02` is specifically about recognizable silhouettes without colour. Tests that pass because sprites use different colours are not sufficient on their own.

### Pitfall 3: Depending on random Easter egg appearance

Verification should never depend on "run it a few times and get lucky." Plan deterministic evidence for `SPRITE-07`.

### Pitfall 4: Reusing stale manual instructions

The Phase 7 draft validation file includes a `--no-color` instruction that does not match the current CLI. Phase 9 should use current commands only.

### Pitfall 5: Skipping traceability updates after verification

Creating `07-VERIFICATION.md` is the main blocker, but it is not the only closeout task. The planner should expect follow-on updates to whatever documents the milestone audit reads after verification exists.

### Pitfall 6: Ignoring fallback-path inconsistencies

The main runtime flow uses shuffled pools, but the fallback persona path still only hashes into `0..6`. If Phase 9 writes a verification report that claims the entire codebase always behaves as a 30-persona pool, the report will be overstated.

---

## Code Examples

### Recommended automated baseline

```bash
cargo test --lib
cargo test --test render_tests
```

### Recommended live verification entry point

```bash
cargo run -- --debug --no-splash
```

### Suggested `07-VERIFICATION.md` evidence row shape

```md
| Requirement | Status | Automated Evidence | Code Evidence | Manual Evidence |
|-------------|--------|--------------------|---------------|-----------------|
| SPRITE-05 | SATISFIED | `test_walk_sprite_dimensions`, `walking_uses_walk_sprite_and_no_blink` | `src/render/sprites.rs` WALK_POSES + `walk_sprite()` | Human confirmed frame readability in debug run |
```

### Suggested Phase 9 split

```text
09-01: Audit current sprite proof, add missing targeted tests if needed, draft verification matrix
09-02: Run blocking human visual review, finalize 07-VERIFICATION.md, refresh traceability docs
```

One plan may be enough if no repairs are needed, but two plans is the safer assumption because the human checkpoint is likely to block completion.

---

## Validation Architecture

`09-VALIDATION.md` should validate the work of Phase 9 itself, not re-document all of Phase 7. A good validation architecture is:

### Phase 9 outputs to validate

1. `.planning/phases/07-sprite-redesign/07-VERIFICATION.md` exists and is complete
2. every `SPRITE-*` requirement has direct evidence links, not summary-only claims
3. any weak proof discovered during verification has been repaired and rerun
4. audit-facing traceability is refreshed after the verification artifact lands

### Evidence layers

| Layer | Purpose | Expected Phase 9 artifact |
|------|---------|---------------------------|
| Automated commands | Prove current code behavior still matches the requirements | command transcripts summarized in `07-VERIFICATION.md` |
| Code inspection | Tie requirements to exact source artifacts | evidence tables in `07-VERIFICATION.md` |
| Human checkpoint | Cover style/readability/recognizability claims | manual verification section in `07-VERIFICATION.md` |
| Phase validation | Prove Phase 9 itself was executed rigorously | `09-VALIDATION.md` |

### Good `09-VALIDATION.md` shape

- Test Infrastructure
- Sampling Rate
- Per-Task Verification Map
- Manual-Only Verifications
- Validation Sign-Off

The commands should stay narrow and fast. Phase 9 does not need full unrelated-suite coverage to be credible.

### Recommended manual-only checks for Phase 9

1. Review regular personas for silhouette/accessory distinction without relying on colour.
2. Review a deterministic sample of Easter egg personas for recognizability.
3. Confirm the 7x7 sprites still fit desks cleanly and speech bubbles/labels remain visually correct in the debug scene.

---

## Planning Guidance

The planner should assume Phase 9 is mostly a verification assembly phase with a modest proof-hardening branch. The highest-value plan is the one that quickly answers:

- which requirements are already strongly proven
- which requirements are only weakly proven
- what is the minimum additional work needed to make the audit pass

The most likely success path is:

1. audit the current source/tests against `SPRITE-01` through `SPRITE-07`
2. tighten evidence only where necessary
3. create `07-VERIFICATION.md`
4. refresh traceability docs that still report sprite requirements as unverified

If the planner keeps that scope discipline, Phase 9 should be short and decisive.
