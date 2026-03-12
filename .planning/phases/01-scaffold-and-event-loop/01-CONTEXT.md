# Phase 1: Scaffold and Event Loop - Context

**Gathered:** 2026-03-12
**Status:** Ready for planning

<domain>
## Phase Boundary

A running Rust binary ("Office Minions") that renders a static office skeleton at 30fps, exits cleanly, and handles terminal edge cases correctly from day one. This is the rendering foundation — no agents, no animations, no JSONL. Just a visible, stable, well-behaved TUI with a checkerboard-floor office.

</domain>

<decisions>
## Implementation Decisions

### Startup Experience
- Brief ASCII art splash screen showing "Office Minions" in stylized block letters — sets the retro pixel-art tone
- Splash holds briefly (~0.5-1s), then quick fade transition to the office view
- After fade, the empty office renders immediately — no loading state needed since Phase 1 has no agent discovery

### Office Skeleton Look
- Full walls and checkerboard floor rendered in Phase 1 — not just a bordered rectangle
- Checkerboard tiles: alternating light/dark squares for the classic pixel-art office floor
- Retro pixel color palette: saturated colors reminiscent of 8/16-bit game palettes (think SNES/GBA era)
- No furniture or sprites in Phase 1 — just the structural shell (walls, floor, room boundaries)
- Office should feel like a room you could put things in, even empty

### Terminal Sizing
- Office scales with terminal size — bigger terminal = bigger visible office area
- Playful in-character "too small" message: something like "The office is too cramped! Resize to at least 80x24" — stays in the Office Minions theme
- Show current dimensions alongside minimum required so user knows how much to resize
- Minimum usable size: ~60x20 (from requirements), display as ~80x24 recommendation

### Project Identity
- Product name: **Office Minions** (not "Vibe Agent Office")
- Binary name: `office-minions` — what users type to launch
- Crate name: `office-minions` — matches binary for `cargo install office-minions`
- ASCII splash art uses "Office Minions" branding

### Claude's Discretion
- Office fill behavior (fill terminal vs centered with margin) — pick what looks best at common terminal sizes
- Exact wall rendering characters (which Unicode blocks for walls, corners, etc.)
- Specific retro palette color values — pick what reads well across terminal themes
- Splash screen ASCII art design
- Fade transition implementation approach

</decisions>

<specifics>
## Specific Ideas

- The splash should set expectations: "this is a charming pixel-art thing, not a system tool"
- Checkerboard floor is a deliberate choice — it's the most recognizable "game tile floor" pattern
- Retro pixel palette means bold, saturated — not muted pastels or modern minimalist grays
- The empty office with checkerboard floor should already look cool on its own, like a game level before characters spawn

</specifics>

<code_context>
## Existing Code Insights

### Reusable Assets
- None — greenfield project, no existing code

### Established Patterns
- None — this phase establishes the foundational patterns (event loop, render architecture, module structure)

### Integration Points
- This phase creates the entry point (`main.rs`), the event loop, and the rendering framework that all subsequent phases build on
- The office tile map / world module created here will be extended in Phase 2 with furniture and sprites

</code_context>

<deferred>
## Deferred Ideas

None — discussion stayed within phase scope

</deferred>

---

*Phase: 01-scaffold-and-event-loop*
*Context gathered: 2026-03-12*
