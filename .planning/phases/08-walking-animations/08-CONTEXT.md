# Phase 8: Walking Animations - Context

**Gathered:** 2026-03-14
**Status:** Ready for planning

<domain>
## Phase Boundary

Agents walk between their desks and fixed activity-zone pads when their state changes, using the existing 7x7 walk frames and cardinal-only movement. This phase covers destination selection, path-followed rendering, and moving-agent UI behavior within the existing office layout. New office layouts, extra interaction modes, or non-terminal renderers remain out of scope.

</domain>

<decisions>
## Implementation Decisions

### Activity-zone layout
- Working agents walk to shared central activity pads in the existing aisle / meeting-table floor area rather than desk-specific pads.
- Only one agent may occupy a destination pad at a time; planners should treat pads as exclusive targets to preserve readability and collision clarity.
- Waiting agents stay at their desks. Phase 8 movement stays focused on Idle <-> Working transitions rather than introducing a separate waiting-zone behavior.
- Each agent keeps a sticky destination preference for the session so repeated trips feel intentional rather than random.

### Mid-walk state changes
- If an agent's live state changes while walking, it should finish the current grid cell and then reroute; no instant mid-cell snapping.
- If the intended destination pad becomes unavailable, the agent should pick another free shared pad instead of stalling or returning to the desk immediately.
- Rapid state flapping should be softened with a short stability window before rerouting so the office does not look twitchy.
- If a session disappears while the agent is still moving, the fade-out should happen from the current walk position rather than forcing a return-to-desk animation first.

### Moving-agent UI behavior
- Name labels follow the walking agent instead of staying anchored to the desk slot.
- Active speech bubbles follow the walking agent while it moves; they remain attached to the sprite rather than being desk-anchored.
- Moving labels and bubbles should stay visible by clamping inside office bounds and flipping above/below the sprite when needed.
- Walking agents should receive a subtle extra motion emphasis beyond the normal status tint so movement reads clearly without dominating the scene.

### Claude's Discretion
- Exact activity-pad coordinates within the existing office floor plan
- Exact duration of the short state-stability window before rerouting
- Exact per-step cadence inside the required ~2-3 ticks-per-cell movement target
- Tie-breaking rules for choosing an alternate free pad
- Exact visual treatment for the subtle walking emphasis

</decisions>

<specifics>
## Specific Ideas

- The office should feel lively, but not crowded or noisy; clarity beats maximal motion.
- Shared central pads are preferred because they make the existing fixed office layout read as a common work area rather than eight isolated desks.
- Movement should stay responsive to real session state, but never so reactive that agents visibly twitch or zig-zag.

</specifics>

<code_context>
## Existing Code Insights

### Reusable Assets
- `src/render/sprites.rs`: `walk_sprite()` and the 7x7 walk-pose tables already exist for every persona; Phase 8 should consume those frames directly.
- `src/render/office.rs`: `desk_slots()` already defines the fixed desk geometry and the renderer already knows how to place sprites, labels, and speech bubbles relative to a sprite position.
- `src/app.rs`: `AgentState` already tracks activity, status, fade progress, flash state, blink state, and lifecycle timing; walking state can extend this model rather than replacing it.

### Established Patterns
- The app runs on a 10 Hz simulation tick in `App::tick()`, which already handles live JSONL updates, inactivity transitions, blink timing, bubble countdowns, and fade-in/fade-out.
- Current office rendering assumes desk-anchored sprites in `render_agents()`, so Phase 8 must explicitly move render coordinates off the desk slot while preserving existing tint and fade behavior.
- Blink behavior is currently tick-driven and global; Phase 8 should suppress blink while walking, consistent with the sprite design locked in Phase 7.

### Integration Points
- `AgentState` in `src/app.rs` is the right place for walk position, destination, and reroute-tracking state.
- `render_agents()` and speech-bubble placement in `src/render/office.rs` must switch from desk-slot coordinates to the agent's current walk position whenever movement is active.
- A new office collision / activity-pad layer will need to derive from the fixed layout constants in `src/render/office.rs` so A* routing respects desks, walls, and furniture.

</code_context>

<deferred>
## Deferred Ideas

None — discussion stayed within phase scope.

</deferred>

---

*Phase: 08-walking-animations*
*Context gathered: 2026-03-14*
