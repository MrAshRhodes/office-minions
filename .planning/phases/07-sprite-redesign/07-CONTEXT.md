# Phase 7: Sprite Redesign - Context

**Gathered:** 2026-03-14
**Status:** Ready for planning

<domain>
## Phase Boundary

Replace all persona sprites with detailed 7x7 32-bit game-console style art. Deliver 30 pre-baked office worker personas (randomly assigned per session), 3 activity poses + blink variants per persona, 2 front-facing walk-cycle frames per persona, rare Easter egg sprites inspired by classic game characters, and update all layout/rendering code (desk slots, tint loops, speech bubble offsets, size guards) for 7x7 dimensions. Walking animation logic itself is Phase 8.

</domain>

<decisions>
## Implementation Decisions

### Persona pool & assignment
- 30 pre-baked office worker personas (up from 6), all reimagined from scratch — no carry-over from v1.0 designs
- Diverse skin tones, hair styles, and body types across the pool — feels like a real team
- Office worker accessories for silhouette distinctness: headsets, coffee mugs, ties, badge lanyards, rolled sleeves, messenger bags, etc.
- Random unique assignment per session: shuffle the 30-persona pool at launch, assign from it so no two agents get the same persona within a session
- Deterministic within a session (seed from session state) so agents keep their look while running

### Art style
- Mix of three 32-bit game console styles across the 30 personas: ~10 SNES/GBA chibi, ~10 Genesis/Mega Drive bold, ~10 Pokemon/Earthbound quirky
- Vibrant & saturated colour palette — sprites should pop against the muted office floor/wall tones
- Dark 1-cell outlines around every sprite silhouette — uses edge columns/rows for border, classic game-sprite technique
- All sprites in a single sprites.rs file (will be large but all compile-time const data)

### Pose design
- Full body changes across the 3 activity poses (not just eyes):
  - Idle: relaxed posture, arms down
  - Working: leaning forward, hands on keyboard area
  - Waiting: arms crossed or fidgeting
- Each pose clearly different at a glance
- Blink variants for all 3 poses (eye cells swapped to closed, same as v1.0 blink_sprite! macro approach but adapted for 7x7 eye positions)

### Walk frame design
- 2 front-facing walk-cycle frames per persona: leg alternation + arm swings
- Frame 1: left leg forward, right arm forward. Frame 2: right leg forward, left arm forward
- Front-facing only (same camera angle as desk poses) — one set of walk frames works for all movement directions
- Consistent dark outlines matching standing poses
- No blink variants during walking — blink suppressed during walk (Phase 8 spec), saves 60 sprite definitions

### Easter egg sprites
- ~5% chance per agent slot of being an Easter egg instead of a regular persona
- Mix of classic mascots and RPG heroes: Sonic, Mario, Link, Pikachu, Mega Man, Pac-Man, Ness, Cloud, Samus, Kirby, etc.
- "Inspired by" designs (silhouette + signature colours) rather than pixel-perfect copies
- Office-worker poses — game characters doing desk work (Mario typing, Sonic waiting impatiently, Link idling with shield by keyboard). Same 3 activity poses + 2 walk frames
- Silent surprise: no visual hint or indicator that an Easter egg is present. Users discover organically
- No duplicate Easter eggs per session — once a character is assigned, removed from the Easter egg pool for that session
- Claude decides the exact count of Easter egg personas based on what's recognizable at 7x7

### Layout updates (SPRITE-06)
- All hardcoded 5x5 references updated to 7x7: `Sprite` type alias, `render_sprite()` loop bounds, `apply_status_tint()` loop bounds
- `SPRITE_HEIGHT` constant in speech bubble code updated from 5 to 7
- Desk slot math updated: `sprite_y_top = top_desk_y.saturating_sub(7)`, `LABEL_OFFSET` from 5 to 7
- `SLOT_WIDTH`, `CLUSTER_WIDTH`, and related spacing constants recalculated for 7-wide sprites
- `blink_sprite!` macro updated for new eye cell positions in the 7x7 grid
- `pose_sprite()` updated to index into the larger persona pool (30 + Easter eggs)

### Claude's Discretion
- Exact head-to-body proportions at 7x7 (whatever maximizes both accessory visibility and facial expression)
- Specific character concepts for all 30 office worker personas and all Easter egg personas
- Exact number of Easter egg characters (guided by what's recognizable at 7x7)
- Unicode block character usage per cell (FULL/UPPER/LOWER/EMPTY choices)
- Colour palette specifics per persona (RGB values)
- `blink_sprite!` macro eye position adaptation for 7x7

</decisions>

<specifics>
## Specific Ideas

- User wants randomized accessories — the 30-persona pool approach satisfies this by giving each session a unique random subset of 6-8 characters from the pool
- Mix of SNES, Genesis, Pokemon art styles keeps the visual variety high — "it should be a mixture of the 3 references, this keeps it varied"
- Easter egg humour comes from game characters doing mundane office work (Sonic impatiently waiting, Mario typing, Link at a desk with his shield)
- Easter eggs should be a "hidden delight" — silent, no indicators, discovered organically over days of use

</specifics>

<code_context>
## Existing Code Insights

### Reusable Assets
- `sprites.rs`: Current `SpriteCell` type, EMPTY constant, Unicode block constants (FULL/UPPER/LOWER), colour shorthands — all reusable, just expand the grid size
- `blink_sprite!` macro: Pattern for generating blink variants — adapt for new eye positions in 7x7 grid
- `pose_sprite()` function: Index lookup pattern — extend to support 30+ personas
- `status_style()` and `apply_status_tint()`: Status tinting logic — update loop bounds from 5 to 7

### Established Patterns
- Sprites defined as const arrays indexed by `POSES[persona][pose]` — same pattern scales to 30+ personas
- `render_sprite()` iterates rows/cols with bounds checking and EMPTY-cell skipping — same logic at 7x7
- Persona assignment via `agent.persona` field (usize index) — extend range from 0-5 to 0-29 (+ Easter eggs)

### Integration Points
- `office.rs` desk slot constants: `SLOT_WIDTH`, `CLUSTER_WIDTH`, `TOP_DESK_ROW_OFFSET`, `BOT_DESK_ROW_OFFSET`, `SPRITE_BELOW_OFFSET`, `LABEL_OFFSET` — all need recalculation for 7x7
- `render_speech_bubble()`: `SPRITE_HEIGHT` const hardcoded to 5 — update to 7
- `app.rs`: Agent persona assignment logic — needs to use shuffled 30-persona pool instead of `persona: slot_index % 6`
- `AgentState.persona`: usize field — range expands, may need Easter egg flag or use indices above 30 for Easter eggs

</code_context>

<deferred>
## Deferred Ideas

None — discussion stayed within phase scope

</deferred>

---

*Phase: 07-sprite-redesign*
*Context gathered: 2026-03-14*
