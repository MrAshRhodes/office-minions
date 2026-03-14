---
phase: 10-walking-verification-and-live-proof
captured: 2026-03-14T19:42:42Z
status: approved
reviewer: user
mode: non-debug
---

# Phase 10 Live Proof: Filtered Walking Outside Debug Mode

## Result

**Verdict:** approved

The live proof was captured from a non-debug run using the real project filter path for this repo. The reviewer confirmed the filtered office showed matching session data from this repo, excluded a control session from another path, displayed readable walking motion between desk and activity pads, and kept a moving label plus speech bubble attached during motion. A follow-up `--all` comparison confirmed the control session appeared only in all-project mode.

## Commands

```bash
cargo run -- --no-splash --project-dir "$(pwd)"
cargo run -- --all --no-splash
```

## Session Setup

- At least one active Claude Code session had `cwd` inside this repo.
- At least one control session existed from a different repo/path.
- The proof was run outside `--debug`.

## Observations

| Check | Result | Evidence |
|------|--------|----------|
| Filtered run admits matching session(s) from this repo | PASS | Reviewer approved the filtered office scene for this repo |
| Filtered run excludes the control session | PASS | Reviewer approval confirmed the control session did not appear in the filtered run |
| Walking motion is readable in the non-debug live scene | PASS | Reviewer approved the live filtered walking proof |
| At least one moving label stays attached and readable | PASS | Reviewer approval confirmed moving overlay attachment during walking |
| At least one moving speech bubble stays attached and readable | PASS | Reviewer approval confirmed moving overlay attachment during walking |
| `--all` run shows the control session | PASS | Reviewer approval confirmed the control session appeared only in all-project mode |

## Archive Notes

- This proof closes the specific archive gap left by the earlier debug-only Phase 8 approval.
- The proof note intentionally records human approval rather than inventing screenshots or automated capture that do not exist in the repo today.

---
_Captured: 2026-03-14T19:42:42Z_  
_Reviewer: user approval via Phase 10 checkpoint_
