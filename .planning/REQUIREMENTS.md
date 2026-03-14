# Requirements: Office Minions

**Defined:** 2026-03-14
**Core Value:** Users can see at a glance what every running Claude Code agent is doing, represented as animated characters in a charming ASCII office

## v1.1 Requirements

Requirements for v1.1 Sprite Improvements milestone. Each maps to roadmap phases.

### Sprite Art

- [x] **SPRITE-01**: All 6 persona sprites redesigned in 32-bit game console style (Sonic/Mario era) at 7x7 cell dimensions with per-cell RGB colours
- [x] **SPRITE-02**: Each persona has visually distinct silhouette (hair shape, accessory) recognizable without colour
- [x] **SPRITE-03**: 3 activity poses per persona (idle, working, waiting) redesigned to match new art style
- [x] **SPRITE-04**: Blink variants for all 3 poses per persona
- [x] **SPRITE-05**: 2 walk-cycle pose frames per persona for walking animation
- [x] **SPRITE-06**: Desk slot layout, tint loops, speech bubble offsets, and size guard updated for 7x7 dimensions
- [x] **SPRITE-07**: Rare Easter egg sprites inspired by 32-bit era game characters (Sonic, Mario, etc.) randomly assigned with low probability as a hidden delight for users

### Walking

- [ ] **WALK-01**: Agents walk between desk and activity zones using A* pathfinding on state change (Idle to Working, Working to Idle)
- [ ] **WALK-02**: Walking uses cardinal-only grid movement (no diagonal) at ~2-3 ticks per cell
- [ ] **WALK-03**: Office collision map (OfficeMap) derived from furniture layout constants prevents walking through walls/desks
- [ ] **WALK-04**: Walking agents render at their path position, not fixed desk slot
- [ ] **WALK-05**: Walk animation suppresses blink cycle during movement

### Project Filter

- [x] **FILTER-01**: By default, agents are filtered to match the current working directory ($PWD)
- [x] **FILTER-02**: `--all` flag shows agents from all projects (v1.0 behavior)
- [x] **FILTER-03**: `--project-dir` flag allows explicit project directory override
- [x] **FILTER-04**: Clear "no agents found" message when filter matches zero sessions (not just empty office)
- [x] **FILTER-05**: Filter uses full cwd path from JSONL, not display name, with correct path encoding

## v2 Requirements

### Distribution

- **DIST-04**: Publish to crates.io for public `cargo install` access

### Polish

- **POLISH-01**: Agent entry/exit animations enhanced with tachyonfx transition effects
- **POLISH-02**: Sub-agent spawning visualization (Task tool child characters near parent)

### Interaction

- **INTERACT-01**: Keyboard focus cycling (Tab to cycle agents, Enter to expand detail)

## Out of Scope

| Feature | Reason |
|---------|--------|
| Interactive agent control (send commands) | Claude Code has no external command API |
| Sound/audio notifications | No reliable cross-platform terminal audio |
| Configurable office layouts | Fixed layout sufficient for monitoring |
| VS Code integration | Terminal-only is the core differentiator |
| Mouse click interaction | View-only tool; keyboard focus deferred to v2 |
| Diagonal walking movement | Terminal cells are ~2:1 aspect ratio; diagonal looks wrong |
| Sprite sizes beyond 7x7 | Diminishing returns; 7x7 gives enough detail for 32-bit style |

## Traceability

| Requirement | Phase | Status |
|-------------|-------|--------|
| SPRITE-01 | Phase 9 | Complete |
| SPRITE-02 | Phase 9 | Complete |
| SPRITE-03 | Phase 9 | Complete |
| SPRITE-04 | Phase 9 | Complete |
| SPRITE-05 | Phase 9 | Complete |
| SPRITE-06 | Phase 9 | Complete |
| SPRITE-07 | Phase 9 | Complete |
| WALK-01 | Phase 10 | Pending |
| WALK-02 | Phase 10 | Pending |
| WALK-03 | Phase 10 | Pending |
| WALK-04 | Phase 10 | Pending |
| WALK-05 | Phase 10 | Pending |
| FILTER-01 | Phase 6 | Complete |
| FILTER-02 | Phase 6 | Complete |
| FILTER-03 | Phase 6 | Complete |
| FILTER-04 | Phase 6 | Complete |
| FILTER-05 | Phase 6 | Complete |

**Coverage:**
- v1.1 requirements: 17 total
- Mapped to phases: 17
- Unmapped: 0
- Complete: 12
- Pending re-verification: 5

---
*Requirements defined: 2026-03-14*
*Last updated: 2026-03-14 — Phase 9 closed the sprite verification gap; Phase 10 remains for walking/live-proof closure*
