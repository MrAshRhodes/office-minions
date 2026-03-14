# Milestones

## v1.0 MVP (Shipped: 2026-03-14)

**Phases:** 5 | **Plans:** 12 | **Commits:** 85 | **Rust LOC:** 5,713
**Timeline:** 2 days (2026-03-12 to 2026-03-14)
**Requirements:** 22/22 satisfied

**Key accomplishments:**
1. Dual-tick TUI binary (30fps render / 10Hz sim) with zero CPU at idle
2. Charming ASCII pixel-art office with 6 chibi persona sprites, furniture, and status bar
3. Activity-mapped poses (18 sprites + 18 blink variants) and auto-dismissing speech bubbles
4. Live JSONL integration — auto-discovers Claude Code sessions with incremental tail-follow parsing
5. clap CLI with --watch-dir, --no-splash, --max-agents, --debug flags
6. Fade-in/fade-out animations, state-change flash effects, smooth splash transition

**Tech debt deferred:**
- AgentStatus::Error rendering exists but unreachable from live data
- select_phrase() phrase tables dead code in production (only --debug)
- No Linux CI pipeline
- cargo publish not yet executed (todo exists)

**Archive:** `.planning/milestones/v1.0-ROADMAP.md`, `v1.0-REQUIREMENTS.md`, `v1.0-MILESTONE-AUDIT.md`

---

## v1.1 Sprite Improvements (Shipped: 2026-03-14)

**Phases:** 5 | **Plans:** 13 | **Commits:** 46 | **Rust/Test LOC:** 13,234
**Timeline:** 1 day (2026-03-14 09:58 +0100 to 2026-03-14 20:47 +0100)
**Requirements:** 17/17 satisfied

**Key accomplishments:**
1. Current-project filtering now scopes the office view cleanly, with a filter-aware empty state and status bar.
2. The sprite system was rebuilt into a 7x7, 40-persona roster with stronger silhouettes and preserved palette tinting.
3. Walking now uses A* routing, cardinal cadence, live anchor rendering, and attached overlays instead of desk-bound snapshots.
4. Phase 7 verification was rebuilt from current code and tests, closing the sprite orphan gap in the milestone audit.
5. Phase 8 verification was rebuilt and finished with an approved non-debug filtered live proof.
6. The milestone now has a complete requirements-to-verification chain across filter, sprite, and walking work.

**Tech debt deferred:**
- Kitty/Sixel renderer exploration remains a follow-up.
- `tests/watcher_tests.rs` still has unrelated timeout failures.
- Nyquist validation files remain present but non-compliant for milestone phases.
- crates.io publishing remains deferred to the next milestone.

**Archive:** `.planning/milestones/v1.1-ROADMAP.md`, `v1.1-REQUIREMENTS.md`, `v1.1-MILESTONE-AUDIT.md`

---
