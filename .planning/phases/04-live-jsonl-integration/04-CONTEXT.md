# Phase 4: Live JSONL Integration - Context

**Gathered:** 2026-03-13
**Status:** Ready for planning

<domain>
## Phase Boundary

The product becomes genuinely useful — real Claude Code agents discovered automatically by scanning `~/.claude/projects/` for JSONL transcript files. Agent activity is reflected live with tool-specific speech bubbles. Agents appear when sessions start, dim when inactive, and are removed after prolonged silence. Subagents get their own sprites. No CLI flags or distribution polish — that's Phase 5.

</domain>

<decisions>
## Implementation Decisions

### Session Discovery
- Scan `~/.claude/projects/` recursively for JSONL files — zero configuration required (TUI-03)
- Use filesystem watcher (notify/notify-debouncer crate via FSEvents on macOS) for instant detection of new/changed files, with fallback to 2-second polling if watcher fails
- Subagent JSONL files (in `/subagents/` subdirectories) each get their own sprite — shows real parallelism
- On startup, only display sessions whose JSONL was modified within the last ~5 minutes — avoids flooding the office with stale ghosts from past sessions

### Tool-to-Activity Mapping
- Semantic grouping of JSONL tool names to existing ToolActivity enum:
  - Read, Grep, Glob → Reading (hand-on-chin pose)
  - Edit, Write → Coding (hands-on-keyboard pose)
  - Bash → Running (working pose)
  - Agent → Coding
  - Text-only assistant responses (no tool_use) → Reading/thinking pose
  - User messages → Waiting
  - No recent activity → Idle
- Speech bubbles show tool-specific real information extracted from JSONL: "reading src/app.rs", "editing office.rs", "running cargo test" — uses actual file/command from tool_use input
- Unknown/new tool names default to Coding/Working status with a generic "busy..." bubble — safe fallback, no crashes on new Claude Code features

### Agent Lifecycle
- Session end detected by inactivity timeout: JSONL not modified for ~60 seconds → agent dims to idle tint; ~5 minutes of silence → sprite removed from office
- Visual transition: agent dims immediately on idle timeout, then simply disappears when removed (Phase 5 adds fade-out polish)
- Desk overflow (>8 agents): evict the longest-idle agent to make room; if all active, show "+N more" in status bar
- Sticky desk assignments: agent keeps its desk position while it exists, even when idle/dimmed — only loses desk when fully removed

### Agent Naming & Identity
- Display label derived from JSONL `cwd` field — last path segment, truncated to 8 chars (matches existing AgentState::label())
- Multiple sessions in same project: append numbered suffix — "vibe-ag", "vibe-a#2", "vibe-a#3"
- Subagents labeled with parent context prefix: "sub:vibe" or similar visual indicator to distinguish from parent sessions
- Persona assignment deterministic from project name (existing persona_from_name() byte-sum mod 6) — same project always gets same character

### Claude's Discretion
- Exact inactivity timeout thresholds (suggested ~60s for idle, ~5min for removal — tune as needed)
- notify crate configuration and debounce interval
- JSONL parsing strategy (tail-follow vs periodic re-read)
- Exact speech bubble text formatting for tool-specific info (truncation, path shortening)
- How to bridge async filesystem events into the synchronous crossterm event loop
- Subagent label prefix format details

</decisions>

<specifics>
## Specific Ideas

- The key value proposition is real monitoring — speech bubbles should show genuinely useful info like which file is being edited or what command is running, not just generic "working" messages
- Subagent sprites showing up as separate characters captures the real parallelism of Claude Code's Agent tool — this is what makes the office feel alive
- The ~5 minute startup filter prevents the office from being a graveyard of yesterday's sessions on launch
- Sticky desks make the office feel stable — agents don't jump around when others come and go

</specifics>

<code_context>
## Existing Code Insights

### Reusable Assets
- `app.rs`: `ToolActivity` enum (Idle/Reading/Coding/Running/Waiting) with `to_status()` and `pose_index()` — direct mapping target for JSONL tool names
- `app.rs`: `AgentState::new()` constructor with persona/blink_offset from name — reuse for JSONL-discovered agents
- `app.rs`: `select_phrase()` phrase tables — extend or replace with tool-specific text from JSONL
- `app.rs`: `App::tick()` with bubble timer and blink cycle — integrate JSONL polling/watcher events here
- `app.rs`: `#[cfg(debug_assertions)]` mock event system — replace with real JSONL events in release builds
- `render/office.rs`: `render_agents()` handles sprite placement at 8 desk slots — reuse as-is

### Established Patterns
- `#[cfg(debug_assertions)]` for demo/mock code, `#[cfg(not(debug_assertions))]` for real code — Phase 4 adds real agent population in release builds
- `SIM_TICK` (100ms / 10Hz) for simulation updates — JSONL state changes processed on this tick
- `AgentState` struct with all display fields — extend with JSONL session tracking (session_id, file path, last_modified)
- Direct `buf[(x,y)]` cell manipulation for rendering — no changes needed to render pipeline

### Integration Points
- `App::default()` — replace empty `Vec::new()` in release builds with initial JSONL scan
- `App::tick()` — add JSONL watcher event processing alongside existing blink/bubble timers
- `App::run()` event loop — integrate filesystem watcher events into the crossterm event polling
- `AgentState` struct — add fields for session tracking (jsonl_path, session_id, last_activity_time)
- `Cargo.toml` — add notify, serde_json, and potentially tokio (if async watcher bridge needed)

</code_context>

<deferred>
## Deferred Ideas

None — discussion stayed within phase scope

</deferred>

---

*Phase: 04-live-jsonl-integration*
*Context gathered: 2026-03-13*
