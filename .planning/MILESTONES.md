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

