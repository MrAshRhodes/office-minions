# Project Retrospective

*A living document updated after each milestone. Lessons feed forward into future planning.*

## Milestone: v1.0 — MVP

**Shipped:** 2026-03-14
**Phases:** 5 | **Plans:** 12 | **Commits:** 85

### What Was Built
- Complete TUI binary with live JSONL agent monitoring (5,713 LOC Rust)
- Charming ASCII pixel-art office with 6 chibi persona sprites, furniture, and status bar
- Activity-mapped poses (18 sprites + 18 blink variants) with auto-dismissing speech bubbles
- Filesystem watcher with incremental tail-follow JSONL parsing
- clap CLI with --watch-dir, --no-splash, --max-agents, --debug flags
- Fade-in/fade-out animations, state-change flash effects, splash transition

### What Worked
- Phase dependency ordering (render -> sprites -> animation -> JSONL -> polish) eliminated integration rework — each phase built cleanly on the previous
- TDD with buffer inspection for render tests caught bugs early without needing a live terminal
- Parallel plan execution in same-wave plans (05-01 and 05-02 ran simultaneously without conflicts)
- Human-verify checkpoints at visual quality gates caught no issues — plans were well-specified enough that automated work matched expectations
- const sprite arrays with no heap allocation kept render path fast and testable

### What Was Inefficient
- Phase 5 VALIDATION.md files created but none reached nyquist_compliant — validation infrastructure ran but didn't close the loop
- STATE.md performance metrics table accumulated raw rows without aggregation — became noisy
- Some decisions logged in STATE.md duplicated PROJECT.md Key Decisions table

### Patterns Established
- `AgentState::new()` as canonical constructor — never struct literals in tests (prevents field-addition breakage)
- Runtime `--debug` flag over `#[cfg(debug_assertions)]` — compile-time gates don't compose with release builds
- `f32` progress fields (fade_progress) over tick counters — enables future interpolation
- `Box<dyn Watcher+Send>` for filesystem watcher — enables transparent PollWatcher fallback
- serde_json::Value for JSONL parsing — avoids struct maintenance as external schema evolves

### Key Lessons
1. Incremental file reading with byte offsets (HashMap<PathBuf, u64>) is the right pattern for tail-follow — re-reading full files doesn't scale
2. File path (not sessionId) is the correct agent identity key — parent and subagent share sessionId
3. Speech bubble adaptive positioning (above vs below sprite) needs explicit height constants, not magic numbers
4. macOS FSEvents coalesces events — watcher filter must accept EventKind::Any, not just Create/Modify

### Cost Observations
- Model mix: ~20% opus (orchestration), ~80% sonnet (execution/verification)
- 2 days from project init to shipped milestone
- Notable: Parallel wave execution saved significant time in phases with independent plans

---

## Cross-Milestone Trends

### Process Evolution

| Milestone | Commits | Phases | Key Change |
|-----------|---------|--------|------------|
| v1.0 | 85 | 5 | Initial build — established phase/plan/wave execution pattern |

### Cumulative Quality

| Milestone | Tests | Rust LOC | Requirements |
|-----------|-------|----------|-------------|
| v1.0 | 117 | 5,713 | 22/22 satisfied |

### Top Lessons (Verified Across Milestones)

1. Phase dependency ordering eliminates integration rework — build bottom-up
2. TDD with buffer inspection is effective for TUI render testing without live terminals
