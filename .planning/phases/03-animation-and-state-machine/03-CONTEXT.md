# Phase 3: Animation and State Machine - Context

**Gathered:** 2026-03-12
**Status:** Ready for planning

<domain>
## Phase Boundary

Agents come alive with activity-mapped sprite poses and speech bubbles driven by state transitions. An explicit FSM governs Idle, Working, and Waiting states. Validation uses mock events in debug builds — no file I/O or JSONL integration. Phase 4 replaces mock events with real transcript monitoring.

</domain>

<decisions>
## Implementation Decisions

### Pose Design
- Eyes + arms change per state; head/hair/accessories stay fixed per persona
- 3 distinct poses per persona: Idle (arms relaxed, sleepy `--` eyes), Working (hands on keyboard, focused `··` eyes), Waiting (hand on chin, open `oo` eyes)
- Error reuses the Working pose body with `XX` eyes + red tint (not a separate pose)
- Shared body template across all 6 personas — only head/hair/accessories differ between personas, arm/body positions are the same for a given state
- Subtle idle blink animation: eyes close briefly every ~4 seconds (using 10Hz sim tick)
- Blink timing offset per agent (random start offset) so agents don't blink in sync

### Speech Bubble Style
- Bubbles appear above the agent sprite with a tail pointer (▼) pointing down
- Box-drawing border characters (┌─┐│└┘) for the bubble frame
- Staggered timing when multiple agents change state simultaneously — delay second bubble by ~1 second to avoid visual overlap
- Speech bubble appears instantly (no typing animation) on state change
- Speech bubble disappears instantly after 3-4 seconds (no fade)
- When a new state change arrives while a bubble is showing, replace immediately with fresh timer

### Activity Text
- Playful, in-character first-person tone — agents "talk" with personality
- Multiple random variants per tool type (2-3 phrases each) for variety
- Examples: "hacking away!", "hmm, let me think...", "*typing furiously*", "ooh, found something!", "anyone there?"
- Tool-type mapping for Phase 4 JSONL integration: Read → reading phrases, Edit/Write → coding phrases, Bash → running phrases, etc.

### Mock Event System
- Debug-default behavior: `#[cfg(debug_assertions)]` auto-cycles agents through mock events on launch
- Mock events cycle through realistic tool sequences: Idle → Read → Edit → Bash → Waiting → Edit → Idle
- Shows off full speech bubble variety and pose transitions during visual verification
- Release builds show empty office (no agents) — waiting for Phase 4 JSONL
- Same pattern as Phase 2 debug demo agents (compiled out in --release)

### Transition Behavior
- State changes are instant: pose and tint swap on the next frame, no fade or tweening
- The speech bubble appearing IS the visual cue for state change
- Game-like snappy feel — here one frame, changed the next

### Claude's Discretion
- Speech bubble border color approach (status-colored borders vs neutral)
- Exact playful phrase variants for each tool type
- Blink animation frame count and exact timing interval
- Mock event cycle timing (exact seconds between state changes)
- Speech bubble text truncation length / max width

</decisions>

<specifics>
## Specific Ideas

- Idle blink should feel like the character is dozing off at their desk — eyes close briefly then reopen
- Playful text should feel like the character is muttering to themselves while working — not announcing to anyone
- Mock event cycle should look like a realistic work session: reading → coding → testing → waiting → coding again
- The instant pop-in/pop-out of bubbles should feel game-like — snappy and responsive, not sluggish

</specifics>

<code_context>
## Existing Code Insights

### Reusable Assets
- `sprites.rs`: 6 persona sprites (PERSONA_0..5) as const 5x5 arrays — extend to multiple poses per persona
- `sprites.rs`: `render_sprite()` and `apply_status_tint()` — reuse for pose rendering
- `sprites.rs`: `status_style()` returns tint Style per AgentStatus — reuse for bubble coloring
- `app.rs`: `AgentStatus` enum (Idle, Working, Waiting, Error) — extend with activity/tool info
- `app.rs`: `AgentState` struct — extend with current activity, speech bubble state, blink timer
- `app.rs`: `tick()` method on 10Hz sim tick — add FSM transition logic and bubble timers here
- `palette.rs`: STATUS_WORKING/WAITING/IDLE/ERROR colors — reuse for bubble borders

### Established Patterns
- `#[cfg(debug_assertions)]` in `App::default()` for demo agents (Phase 2 precedent) — same pattern for mock events
- `SpriteCell` as `(&'static str, Color, Color)` tuple — same pattern for pose variants
- Direct `buf[(x, y)]` cell manipulation — same approach for speech bubble rendering
- `const` sprite arrays — extend to `const` pose arrays per state

### Integration Points
- `render_agents()` in `office.rs` — add speech bubble rendering after sprite + tint
- `App::tick()` — add FSM state machine logic, bubble timer countdown, blink cycle
- `AgentState` struct — add fields for current activity text, bubble visibility, blink phase
- `sprites::PERSONAS` array — restructure to PERSONAS[persona][pose] or similar

</code_context>

<deferred>
## Deferred Ideas

None — discussion stayed within phase scope

</deferred>

---

*Phase: 03-animation-and-state-machine*
*Context gathered: 2026-03-12*
