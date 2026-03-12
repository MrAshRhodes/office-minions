# Phase 2: Office Rendering and Static Agents - Context

**Gathered:** 2026-03-12
**Status:** Ready for planning

<domain>
## Phase Boundary

Transform the empty office skeleton into a furnished, populated room. The office tile map gets walls, desks, furniture, and decoration zones rendered in Unicode block characters. Placeholder agent sprites (5x5 chibi pixel characters) appear at assigned desk positions, color-coded by status and labeled with project names. A retro-styled status bar shows agent counts and states. No animation, no JSONL integration — static visuals only.

</domain>

<decisions>
## Implementation Decisions

### Office Layout & Furniture
- Full office scene: desks plus break area, whiteboard on back wall, meeting table, plants/decorations
- Two rows of 4 desks facing each other across a center aisle (8 desks total, fixed)
- Simple table-top desks (3-4 char wide) using block/box-drawing characters — clean, doesn't compete with sprites
- Office layout is fixed (not dynamic) — centered in terminal with margins when terminal is larger than needed
- Walls extend to fill terminal, but the furniture cluster has a fixed max width and stays centered
- Claude has discretion on exact placement of break area, meeting table, whiteboard, and decorations
- Decorations filled in by Claude — whatever fits the retro office vibe (plants, water cooler, clock, rug, coat rack, etc.)

### Sprite Character Design
- Chibi pixel characters (round heads, small bodies) — classic RPG overworld style (Pokémon/Stardew Valley era)
- 5x5 character grid using full-block + half-block Unicode characters
- Terminal colors used to enhance character detail (hair color, shirt color, accessories)
- 6 distinct persona variants, differentiated by a mix of:
  - Different body/hair colors
  - Different head/body shapes (tall/short, round/square head)
  - Accessories (hats, glasses, ties, headphones)
  - Claude picks the best combination that works within 5x5 block characters
- Single static pose per persona for Phase 2 (Phase 3 adds activity-based poses)

### Status Color-Coding
- Whole-sprite tint for status indication:
  - Idle: dim/greyed out (light block characters ░)
  - Working: green tint
  - Waiting: yellow tint
  - Error: red tint
- Expressive eyes that match status:
  - Idle: sleepy eyes (--)
  - Working: focused eyes (··)
  - Error: XX eyes
  - Waiting: open eyes (oo) or similar
- Double readability: status is visible from both color tint AND eye expression

### Agent Placement & Labels
- Agents positioned behind their desks, facing the viewer (classic overhead RPG perspective)
- Top-row agents above their desks looking down; bottom-row agents below their desks looking up
- Truncated project directory name displayed below each sprite (max ~8 chars, centered)
- Label shows last segment of project path (e.g., "vibe-ag" from "vibe-agent-office")
- When more than 8 active agents: first 8 get desks, overflow shown as "+N more" in status bar

### Status Bar
- Compact summary format: agent count + state breakdown + keyboard shortcuts
- Full retro styled — matches the office's pixel-art aesthetic (accent colors, retro borders/styling)
- Status counts use corresponding state colors (green for working, yellow for idle, red for error)
- Only `q:quit` shortcut shown for Phase 2 (more added as features arrive in later phases)
- Overflow indicator ("+N more agents") appears dynamically only when desks are full

### Claude's Discretion
- Exact decoration items and their placement within the office
- Specific Unicode characters for furniture rendering
- Persona variant designs (specific color combos, accessories, shapes)
- Exact retro styling for the status bar (borders, separators, font weight)
- How to handle the whiteboard visual on the back wall
- Meeting table design and placement
- Eye character choices for each status state
- Spacing between desks and between rows

</decisions>

<specifics>
## Specific Ideas

- Terminal colors should enhance characters — not just tinting but using color for hair, shirts, accessories
- Chibi style specifically: big round head relative to body, like RPG overworld sprites
- The office should feel like a charming pixel-art game scene — the kind of thing you'd screenshot and share
- Status is readable two ways: color tint (for quick glance) AND eye expression (for accessibility/detail)
- Retro pixel color palette carries forward from Phase 1 — saturated 8/16-bit era colors, not muted pastels
- The existing checkerboard floor (Phase 1) stays — furniture and sprites are placed on top of it

</specifics>

<code_context>
## Existing Code Insights

### Reusable Assets
- `palette.rs`: 8 defined colors (FLOOR_LIGHT, FLOOR_DARK, WALL_FACE, WALL_TOP, WALL_SHADOW, ACCENT, SPLASH_TEXT, BG_DARK) — extend with agent/status/furniture colors
- `office.rs`: Renders walls (back wall 3-row depth illusion, side walls) and checkerboard floor — extend with furniture and sprite rendering
- `render/mod.rs`: Size guard (60x20 min) + AppState dispatch — add new render calls for agents and status bar
- `app.rs`: AppState enum (Splash/Office), 30fps/10Hz tick loop — extend with agent state data

### Established Patterns
- `impl Widget for &App` pattern (ratatui 0.30) — all rendering through this trait
- Direct `buf[(x, y)]` cell manipulation for pixel-level control — same approach for sprites and furniture
- `palette` module for centralized color constants — extend, don't scatter colors
- Binary+lib split (src/lib.rs + src/main.rs) for integration test access

### Integration Points
- `office::render_office()` — add furniture rendering after floor, before status bar
- `STATUS_BAR_ROWS = 1` already reserved at bottom of office — implement actual status bar content
- `App` struct — add agent collection/state data for rendering
- `palette` module — add new colors for agent status, furniture, status bar styling

</code_context>

<deferred>
## Deferred Ideas

None — discussion stayed within phase scope

</deferred>

---

*Phase: 02-office-rendering-and-static-agents*
*Context gathered: 2026-03-12*
