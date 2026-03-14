# Stack Research

**Domain:** Rust TUI — v1.1 additions: redesigned sprites, A* walking animations, project directory filtering
**Researched:** 2026-03-14
**Confidence:** HIGH (core libraries verified via docs.rs and official documentation)

---

> **Scope note:** This file covers only what is NEW for v1.1. The validated v1.0 base stack
> (Rust 1.86, ratatui 0.30, crossterm 0.28, notify 8.2, clap 4.6, serde_json) is
> already in `Cargo.toml` and does not need re-researching.

---

## Recommended Stack

### New Dependencies

| Technology | Version | Purpose | Why Recommended |
|------------|---------|---------|-----------------|
| pathfinding | 4.15.0 | A* grid pathfinding for agent walking | The canonical Rust pathfinding crate. `astar()` takes a start node, successors closure, Manhattan heuristic closure, and success predicate — returns `Option<(Vec<N>, C)>`. MSRV 1.77.2, well within project's 1.86 minimum. Includes a `Grid` struct that manages rectangular grids with automatic edge creation. Zero allocations at definition time — paths computed on demand per state change. |

**That is the only new crate.** The other two features (sprite redesign and project filtering) require zero new dependencies — see rationale below.

---

### Feature Implementation Map

| Feature | Dependency Change | Implementation Approach |
|---------|------------------|------------------------|
| Redesigned sprites | None — extend existing `sprites.rs` | Expand `5x5 const Sprite` arrays: use `UPPER`/`LOWER`/`FULL` block combinations plus `Color::Rgb` already in use. Add walk-cycle pose variants alongside existing Idle/Working/Waiting. |
| A* walking animations | Add `pathfinding = "4"` | Compute path on `ToolActivity` state change. Store `Vec<(u16, u16)>` waypoints on `AgentState`. Advance one step per sim tick. Clear path on arrival. |
| Project directory filtering | None — use `std::env::current_dir()` + `std::path::Path::starts_with()` | Read `$PWD` at startup. Compare against JSONL `cwd` field already parsed by `jsonl::project_name_from_cwd()`. Filter in `scan_claude_projects()`. Add `--project-filter` CLI flag via existing clap. |

---

## Sprite Redesign — No New Dependencies

The v1.0 sprites already use `Color::Rgb(r, g, b)` throughout `sprites.rs`. ratatui 0.30's `Style` supports full 24-bit true color via `Color::Rgb`. The `SpriteCell = (&'static str, Color, Color)` type and `Sprite = [[SpriteCell; 5]; 5]` type are already defined.

To make sprites more detailed and colourful:

1. **Expand the sprite grid.** Changing from `5x5` to `7x7` or `9x9` requires updating the `Sprite` type alias and the `render_sprite()` call-sites in `office.rs`. No new crate.

2. **Add walking poses.** Extend `POSES[6][3]` to `POSES[6][5]` (Idle, Working, Waiting, WalkLeft, WalkRight) or add a separate `WALK_FRAMES[6][4]` array for a 4-frame walk cycle. Same `const Sprite` pattern already in use.

3. **Half-block technique (optional).** ratatui 0.30 supports the `UPPER`/`LOWER` half-block characters already in use in `sprites.rs`. This gives effectively 2x vertical pixel density within the same cell count — no new dependency required.

**Confidence: HIGH** — verified against existing `src/render/sprites.rs` which already uses `Color::Rgb`, `FULL`, `UPPER`, `LOWER` block characters, and ratatui 0.30 docs confirming full 24-bit color support.

---

## A* Pathfinding — `pathfinding = "4"`

### Why pathfinding crate (not custom BFS)

The office grid is small (roughly 60x20 terminal cells). The `pathfinding` crate's `astar()` function uses a closure-based API that fits naturally without graph pre-construction:

```rust
use pathfinding::prelude::astar;

// (x, y) as u16 — matches ratatui coordinate space
let path = astar(
    &start_pos,
    |&(x, y)| {
        // Four cardinal directions, skip wall/furniture cells
        [(x+1,y),(x-1,y),(x,y+1),(x,y-1)]
            .iter()
            .filter(|&&p| is_walkable(p, &office_layout))
            .map(|&p| (p, 1u32))
            .collect::<Vec<_>>()
    },
    |&(x, y)| manhattan(x, y, goal.0, goal.1),
    |&p| p == goal,
);
```

The return type is `Option<(Vec<(u16, u16)>, u32)>`. Store the `Vec` as `walk_path: Vec<(u16, u16)>` on `AgentState`. Advance one step per sim tick.

### Integration with existing tick loop

The existing 10Hz sim tick in `App::tick()` already advances per-agent state. Walking fits cleanly:

```
on state change → compute astar path → store on agent
per tick:        → if walk_path non-empty → pop next cell → update agent.pos
                 → if walk_path empty     → agent arrived → clear path
```

No new tick rate, no new thread, no async.

### Grid representation

Do NOT use the `pathfinding::Grid` struct. The office layout is hardcoded in `render/office.rs` as const coordinates. Build a simple `HashSet<(u16, u16)>` of obstacle cells once at startup (desks, walls) and pass it to the successors closure. The `Grid` struct is designed for dynamic vertex add/remove — overkill for a static office.

**Confidence: HIGH** — pathfinding 4.15.0 verified on docs.rs; astar function signature verified; MSRV 1.77.2 confirmed compatible with project's 1.86 baseline.

---

## Project Directory Filtering — No New Dependencies

The JSONL `cwd` field is already parsed. The `.claude/projects/` directory encodes project paths as hyphen-separated folder names (e.g. `-home-user-myproject`), but the `cwd` field inside the JSONL file contains the actual absolute path.

The filter implementation:

```rust
// In AppConfig / CliArgs
pub project_dir: Option<PathBuf>,  // --project-dir flag via clap

// In scan_claude_projects / handle_fs_event
fn matches_project_filter(cwd: &str, filter: &Path) -> bool {
    Path::new(cwd).starts_with(filter)
        || Path::new(cwd).canonicalize().ok().as_deref() == Some(filter)
}
```

`std::path::Path::starts_with()` handles the prefix-match case (filter `/Users/ashley/proj` matches cwd `/Users/ashley/proj/subdir`). Use `std::env::current_dir()` to default the filter to `$PWD` when no explicit `--project-dir` is passed.

This is pure `std` — no glob crate, no regex crate needed. The filtering happens at the same point where `project_name_from_cwd()` is already called.

**Confidence: HIGH** — `std::path::Path::starts_with()` is stable Rust stdlib since 1.0. `std::env::current_dir()` is stable. No version concerns.

---

## Installation

```toml
# Cargo.toml — only addition needed for v1.1
[dependencies]
# ... existing deps unchanged ...
pathfinding = "4"
```

```bash
# Verify pathfinding resolves
cargo add pathfinding
cargo build
```

---

## Alternatives Considered

| Recommended | Alternative | Why Not |
|-------------|-------------|---------|
| `pathfinding = "4"` (astar function) | `pathfinding::Grid` struct | Grid is designed for dynamic add/remove of walkable vertices. The office layout is static — a `HashSet` obstacle set + astar closure is simpler and avoids constructing a Grid object per frame. |
| `pathfinding = "4"` (astar function) | Custom BFS from scratch | The crate is 4 lines in Cargo.toml and zero boilerplate. Rolling a correct BFS with proper visited-set tracking is 50+ lines with edge cases. No benefit. |
| `pathfinding = "4"` (astar function) | `hierarchical_pathfinding` crate | HPA* is for large maps (hundreds of cells). The office is ~50x15 walkable cells. Hierarchical overhead adds complexity for no performance gain at this scale. |
| `std::path::Path::starts_with()` | `glob` or `globset` crate | The filter pattern is a directory prefix match, not a shell glob. `starts_with()` is exact and zero-overhead. Glob patterns only needed if users write `~/proj/*` syntax — not required here. |
| Extending const sprite arrays in-place | `ratatui-image` for PNG sprites | ratatui-image renders actual image files via Sixel/Kitty protocol. Adds a ~200KB dependency and requires image assets. The pixel-art aesthetic works better with Unicode blocks than scaled PNG images in a terminal. |
| Larger const `Sprite` arrays (7x7) | Canvas widget with HalfBlock marker | Canvas is higher-level and adds coordinate transform overhead. Direct buffer writes (`buf[(x,y)].set_symbol()`) are what v1.0 already uses — stay consistent. |

---

## What NOT to Add

| Avoid | Why | Use Instead |
|-------|-----|-------------|
| `rayon` | Pathfinding and sprite updates take microseconds on a 50x15 grid with ≤8 agents. Parallelism adds thread overhead that exceeds the work. | Single-threaded game loop already in place |
| `tokio` | v1.0 uses a synchronous crossterm event loop (`event::poll` with timeout). Adding tokio for async requires rewriting the entire event loop. | Existing sync loop — pathfinding is computed inline, fits within one tick |
| `tachyonfx` | Listed in the v1.0 research as optional. Walking animations are driven by waypoint stepping, not cell-level shader effects. Adds complexity without adding to the walking animation feel. | Manual `fade_progress` f32 already used for fade-in/fade-out |
| `tracing` | Not in current Cargo.toml. Walking animations don't require structured logging to implement correctly. | `eprintln!` gated on `cfg(debug_assertions)` is sufficient for development |
| `globset` / `glob` / `ignore` | Project filtering is a path prefix comparison — glob matching is unnecessary complexity for this use case. | `std::path::Path::starts_with()` |

---

## Version Compatibility

| Package | Compatible With | Notes |
|---------|-----------------|-------|
| pathfinding 4.15.0 | Rust 1.86 (project MSRV) | pathfinding MSRV is 1.77.2 — fully compatible. No feature flags needed. |
| pathfinding 4.15.0 | ratatui 0.30, crossterm 0.28 | No shared dependencies. Pathfinding is pure algorithmic code, no I/O or async. |
| ratatui 0.30 | crossterm 0.28 | Confirmed: ratatui 0.30 supports crossterm 0.28 via `crossterm_0_28` feature flag (already the default for this project's pin). |

---

## Sources

- https://docs.rs/pathfinding/latest/pathfinding/ — version 4.15.0 confirmed, MSRV 1.77.2 (HIGH confidence)
- https://docs.rs/pathfinding/latest/pathfinding/directed/astar/fn.astar.html — full function signature and example verified (HIGH confidence)
- https://docs.rs/pathfinding/latest/pathfinding/grid/struct.Grid.html — Grid struct methods verified; decision to use HashSet instead confirmed (HIGH confidence)
- https://ratatui.rs/highlights/v030/ — ratatui 0.30 crossterm_0_28 feature flag confirmed (HIGH confidence)
- https://doc.rust-lang.org/std/path/struct.Path.html#method.starts_with — starts_with stable since Rust 1.0 (HIGH confidence)
- Existing `src/render/sprites.rs` — Color::Rgb already in use throughout; SpriteCell and Sprite types already defined (HIGH confidence, direct code inspection)
- Existing `src/jsonl.rs` — cwd field already parsed; project_name_from_cwd already exists (HIGH confidence, direct code inspection)
- https://github.com/ratatui/ratatui/issues/1298 — crossterm version compatibility advisory (MEDIUM confidence)

---

*Stack research for: v1.1 additions — redesigned sprites, A* walking animations, project directory filtering*
*Researched: 2026-03-14*
