# Pitfalls Research

**Domain:** Rust TUI — sprite redesign, A* walking animations, project directory filtering (v1.1 additions to existing system)
**Researched:** 2026-03-14
**Confidence:** HIGH (first-hand codebase analysis, live `.claude/projects/` observation) / MEDIUM (A* integration specifics, ratatui animation patterns)

---

## Critical Pitfalls

### Pitfall 1: Adding Walking Position to AgentState Breaks Desk-Slot Index Coupling

**What goes wrong:**
`render_agents` in `office.rs` pairs agents by Vec index to desk slot index: `agents[i]` renders at `slots[i]`. When walking is added, a moving agent is no longer at its home slot — but if position is stored as a `(u16, u16)` override, the slot-index render loop silently ignores it. Agents teleport back to their desk slot each frame, or the walking position and the slot rendering path conflict.

**Why it happens:**
The current rendering contract is implicit: agent position equals `slots[persona_index]`. There is no `position` field on `AgentState`. Adding A* without first formalizing position ownership means two code paths will write to the same buffer cells in the same frame — the slot renderer draws the sprite at the desk, then the walking renderer draws it mid-path — and whichever runs last wins, but both leave ghost cells from the other's draw pass.

**How to avoid:**
Add a `position: Option<(u16, u16)>` field to `AgentState` that overrides the desk-slot position during walking. Update `render_agents` to use `agent.position.unwrap_or_else(|| slot_position(i))`. When a walk completes, set `position` back to `None`. This makes the contract explicit and keeps rendering in one code path. Never write sprite cells to the buffer from both the slot renderer and a separate walk renderer in the same frame.

**Warning signs:**
- A "walking" renderer function called from a different call site than `render_agents`
- `AgentState` has a `walk_path` field but no `current_position` field
- Sprite ghost artifacts visible at desk slots while agent appears mid-walk

**Phase to address:** Walking Animation phase — before implementing any path-following logic, add and test the position override field.

---

### Pitfall 2: Walking on a Grid Where Terminal Columns Are Not Square Pixels

**What goes wrong:**
A* is implemented on a grid where one unit equals one terminal cell. The pathfinder produces a path from desk A to desk B in grid coordinates, the sprite is moved one cell per tick — and the movement looks jittery or unnaturally horizontal-biased because a terminal cell is approximately 2:1 width-to-height in most font configurations. Diagonal moves cover less visual distance than straight moves, creating lopsided-looking paths.

**Why it happens:**
A* on a square grid assumes equal cost in all directions. Terminal cells are ~twice as wide as tall. A path that looks geometrically correct in grid coordinates looks horizontally stretched visually. Additionally, the desk positions in the existing layout use `u16` column/row coordinates — the cluster width is 44 columns but desk rows are ~10 rows apart, so the "office" is visually wider than it is tall. Paths through the aisle that look diagonal on a square grid appear nearly horizontal in the terminal.

**How to avoid:**
Use cardinal-only movement in A* (no diagonals). This matches how terminal layouts work and looks natural — characters step left/right/up/down one cell at a time. Assign directional cost ratios if needed: vertical moves cost 2 (because one row looks like two columns visually). Pre-validate the office walkable grid against the actual `Rect` dimensions at startup rather than hardcoding it. Test with `--debug` mode and a visible path trace before integrating with the live agent system.

**Warning signs:**
- A* implementation using `(±1, ±1)` diagonal neighbors
- Walkable grid dimensions hardcoded to match column count rather than derived from `area.width` and `area.height`
- Paths that look correct when printed as coordinate pairs but look strange visually

**Phase to address:** Walking Animation phase — define the walkable grid and movement cost model before writing the pathfinder.

---

### Pitfall 3: Sprite Position Off-by-One at Walk Destination Causes Flicker

**What goes wrong:**
The A* path terminates at coordinates (desk_x, sprite_y) as computed by `desk_slots()`. But `desk_slots()` is called with a `cluster_y0` that depends on `area.top() + WALL_ROWS`, and `cluster_x0` depends on `interior_width` — both derived from the terminal's current `Rect`. If the walk path was computed at one terminal size and the terminal is resized mid-walk, the path's final coordinate no longer matches the desk position, and the sprite stops one cell off. On the next tick, the position is snapped to the desk, creating a one-frame flicker.

**Why it happens:**
Walking paths are precomputed and stored. Office layout positions are computed at render time from the current `Rect`. These two computations become inconsistent when the terminal is resized. The flicker happens because position override is cleared (walk done) before the destination coordinates are reconciled with the live layout.

**How to avoid:**
Store walk destinations as desk slot indices (0–7), not absolute buffer coordinates. Resolve the absolute position from the slot index at render time using the current `Rect`. The walk completion check compares current position to the slot's live-resolved coordinate each tick, not a stored coordinate. Alternatively, restart the walk on resize (the walk is short enough that this is acceptable). Add a test: render at 80x24, compute a walk path, assert all path positions fall within the floor area bounds.

**Warning signs:**
- Walk path stored as `Vec<(u16, u16)>` absolute coordinates
- Walk completion check is `current_pos == path.last()`  where `path.last()` was computed at startup
- No handling of terminal resize in the walking state machine

**Phase to address:** Walking Animation phase — encode destinations as slot indices from the start.

---

### Pitfall 4: Project Directory Filter Breaks on Claude Code's Path Encoding Scheme

**What goes wrong:**
The filter feature tries to match the current working directory against the JSONL session directory to find agents belonging to "this project." The naive approach normalizes `std::env::current_dir()` and compares it to the `cwd` field extracted from JSONL. This fails in practice because the project folder under `~/.claude/projects/` is named with a slash-to-dash encoded path (e.g., `/Users/ashley/proj/vibe-agent-office` → `-Users-ashley-proj-vibe-agent-office`), and the matching logic needs to go through the same encoding to filter correctly.

**Why it happens:**
Claude Code stores sessions under `~/.claude/projects/[encoded-path]/[uuid].jsonl`. The encoded path replaces every `/` in the absolute path with `-`. The existing `project_name_from_cwd()` function extracts only the last path segment (e.g., `"vibe-agent-office"`) from the `cwd` field inside the JSONL — it does not reconstruct or match the full path. A filter that calls `current_dir()` and does a suffix match on the project name will falsely include sessions from any project with the same directory basename across all of the user's projects.

**Observed real encoding (from live `.claude/projects/`):**
```
/Users/ashley.rhodes/proj/scripts/learning-projects/vibe-agent-office
→ -Users-ashley-rhodes-proj-scripts-learning-projects-vibe-agent-office
```
The encoded name is deterministic: replace each `/` with `-`. Note: some session dirs include a short hex suffix (4 chars), likely for disambiguation when the same path is used with different git worktrees.

**How to avoid:**
Implement `cwd_to_project_dir_name(cwd: &str) -> String` that replicates Claude's encoding: `cwd.replace('/', "-")`. In the filter, compare `env::current_dir()` encoded via this function against the name of each JSONL's parent directory under `~/.claude/projects/`. Fall back to matching on the `cwd` field inside each JSONL directly when the directory match is ambiguous. Test against real `~/.claude/projects/` paths, not synthetic ones — the hex suffix edge case must be handled.

**Warning signs:**
- Filter logic uses `project_name_from_cwd()` (which returns only the last segment) for the full-path match
- No test comparing encoded paths against actual `~/.claude/projects/` directory names
- Filter works in one demo project but silently includes sessions from unrelated projects with the same folder name

**Phase to address:** Project Filtering phase — implement and test path encoding before integrating the filter into `scan_claude_projects`.

---

### Pitfall 5: Redesigned Sprites Break the `apply_status_tint` EMPTY Cell Detection

**What goes wrong:**
The current `apply_status_tint` function identifies transparent (EMPTY) cells by checking `cell.symbol() != " "`. The new sprite designs add more detail and may use space characters as actual visual elements (e.g., a space with a non-Reset background color for a clothing pattern). After the redesign, `apply_status_tint` incorrectly skips these cells — leaving colored background cells untinted — producing a visual glitch where part of the sprite responds to status tinting and part does not.

**Why it happens:**
`EMPTY` is defined as `(" ", Color::Reset, Color::Reset)`. The tint skip condition checks only the symbol (`" "`), not the background color. Any SpriteCell that uses a space character with a visible background (e.g., a colored backdrop for a shirt detail) looks like EMPTY to the tint logic, but is actually a visible pixel.

**How to avoid:**
Update `apply_status_tint` to match the full EMPTY definition: skip only when `symbol == " " && bg == Color::Reset`. Since the function reads from the buffer (not the sprite array directly), check `cell.style().bg == Some(Color::Reset) || cell.style().bg == None` in addition to `cell.symbol() == " "`. Write a render test that draws a redesigned sprite, applies tint, and asserts the colored-background space cells received the tint modifier.

**Warning signs:**
- New sprites use `(" ", COLOR_X, RESET)` or `(" ", RESET, COLOR_X)` cells for visual detail
- `apply_status_tint` only checks `cell.symbol() != " "` without checking background
- Tinting looks partial or patchy on the new designs in the demo

**Phase to address:** Sprite Redesign phase — update `apply_status_tint` as part of the sprite redesign work, not after.

---

### Pitfall 6: Walking Frame Animation Conflicts with Existing Blink Cycle

**What goes wrong:**
The existing system uses `is_blinking: bool` (toggled by `blink_phase % 40 == 0`) to select the blink sprite variant. Walking frames add a third dimension to sprite selection: pose (0/1/2), blink state (true/false), and walk frame (0/1/2 for stride cycle). The `pose_sprite(persona, pose, is_blinking)` function signature must be extended. If the walking frame is bolted on as a separate render call rather than integrated into the sprite selection, the blink and walk layers overwrite each other in the buffer.

**Why it happens:**
`pose_sprite` returns `&'static Sprite` indexed by `[persona][pose][blink]`. Adding a walk frame requires a 4th dimension. A developer might add walking sprites as a separate `WALK_POSES` array and call `render_sprite` twice in the same frame — once for the walk frame and once for the blink state — letting the second call overwrite the first.

**How to avoid:**
Add walking frames as additional pose indices or as a parallel array selected before calling `render_sprite` — not as a separate render call. The selection logic should be: if walking, use walk frame sprite; otherwise use `pose_sprite(persona, activity_pose, is_blinking)`. Single render call per agent per frame. Walking frames should also have blink variants if the walk cycle is long enough that a blink is likely during it.

**Warning signs:**
- Two calls to `render_sprite` for the same agent in the same frame
- `WALK_POSES` defined but `pose_sprite` not updated to use it
- Blinking stops working when an agent is walking

**Phase to address:** Walking Animation phase — extend sprite selection before adding walk frames.

---

### Pitfall 7: Filter Hides All Agents When `current_dir()` Does Not Match Any Session

**What goes wrong:**
The project filter is enabled and `env::current_dir()` returns a path that has no matching JSONL session (e.g., user ran `office-minions` from their home directory, or the binary was installed globally and run from a context outside any Claude project). The office shows zero agents with no explanation. The user thinks the app is broken or no agents are running.

**Why it happens:**
Filtering is a binary decision: either match current project or show all. A strict filter with no fallback silently produces an empty office. The existing "No agents" state (visible status bar message) handles this visually, but the user does not know whether zero agents means "no agents running" or "filter excluded all agents."

**How to avoid:**
Make filtering opt-in, not the default. Provide a `--filter-project` / `--project-dir PATH` flag rather than automatically filtering based on `current_dir()`. When filtering is active and zero agents match, display a distinguishable message: "Filtering to: [path] — no agents found" vs the unfiltered "No active agents." Never silently produce an empty office without an explanation. The fallback behavior (no flag = show all) preserves the existing behavior and avoids breaking current users.

**Warning signs:**
- Auto-detection of "current project" with no CLI flag to disable it
- Status bar shows same "No active agents" message whether filtering is active or not
- No test for the zero-match case with filtering enabled

**Phase to address:** Project Filtering phase — design the UX for the empty state and the CLI flag before implementing detection logic.

---

## Technical Debt Patterns

| Shortcut | Immediate Benefit | Long-term Cost | When Acceptable |
|----------|-------------------|----------------|-----------------|
| Hardcoding walk waypoints as absolute `(u16, u16)` constants | Faster to implement | Breaks on terminal resize; must be recomputed if layout changes | Never — always derive from slot indices and current `Rect` |
| Implementing A* on a fixed 44×15 grid instead of deriving grid from `area` | Simpler grid setup | Waypoints outside actual floor area; furniture collision map wrong on narrow terminals | Never for release; acceptable in initial dev/testing with `--debug` only |
| Adding `walk_path: Vec<(u16, u16)>` directly to `AgentState` | Obvious location | `AgentState` grows in size; cloned on every `agents.clone()` call; path is recomputed less often than needed | Acceptable if path is `Option<Vec<_>>` and only populated when walking |
| Matching project filter on last path segment only | Simple to implement | False matches when two projects share a directory name (e.g., multiple `src` or `main` dirs) | Never — always use full path encoding match |
| Making filter auto-detect from `current_dir()` without a CLI flag | Feels magical | Breaks in unexpected run contexts; empty office with no explanation | Never without a clear override flag |
| Increasing sprite grid from 5×5 without updating all consumers (`apply_status_tint`, speech bubble positioning, `SPRITE_HEIGHT` constant) | More sprite detail | Bubble appears above/below wrong position; tint region misses new cells | Never — any sprite size change must update all callers in one PR |

---

## Integration Gotchas

| Integration | Common Mistake | Correct Approach |
|-------------|----------------|------------------|
| A* pathfinder + office layout | Computing walkable grid at compile time (const) | Derive walkable grid from the current `area: Rect` at runtime; furniture positions are also layout-relative |
| AgentState + walking position | Storing absolute terminal coordinates in `AgentState` | Store desk slot index as home; store walk step index into a path; resolve absolute coords at render time |
| Path encoding for project filter | Using `project_name_from_cwd()` (last segment only) for full-path matching | Implement `cwd_to_encoded_dir(cwd: &str) -> String` doing `replace('/', "-")` and match against the actual directory name under `~/.claude/projects/` |
| Walking animation + fade_progress | Starting walk while `fade_progress < 1.0` (agent still fading in) | Gate walk trigger on `fade_progress >= 1.0`; don't start walking until agent is fully visible |
| Walking animation + blink cycle | Walk frame selection in a separate branch that ignores `is_blinking` | Integrate walk frame + blink into one sprite selection function returning `&'static Sprite` |
| New sprite dimensions + speech bubble | Speech bubble uses `SPRITE_HEIGHT: u16 = 5` hardcoded in `render_speech_bubble` | If sprite grid size changes, update the `SPRITE_HEIGHT` constant and all offset calculations in one commit |

---

## Performance Traps

| Trap | Symptoms | Prevention | When It Breaks |
|------|----------|------------|----------------|
| Re-running A* every tick for each walking agent | CPU spike to 20%+ with 4+ walking agents at 10Hz | Pre-compute path once when walk starts; store as `Vec<(u16, u16)>`; advance step index each tick | With 4+ simultaneous walkers at 10Hz |
| Allocating a new walkable grid `Vec` on every tick | Allocation pressure at 10Hz; increased GC pauses | Pre-allocate walkable grid once at startup; update only when terminal resizes | With any animation; ratatui TUIs are sensitive to allocation in the hot path |
| Re-encoding all `cwd` fields on every JSONL scan to apply filter | Extra string allocations on every startup scan | Encode the filter path once at startup (`env::current_dir()` → encoded string); store in `AppConfig` |At startup only, but wastes time proportional to number of JSONL files |
| Walking path includes furniture collision cells not updated after terminal resize | Agent appears to walk through desk | Invalidate cached walkable grid on `Event::Resize`; recompute next time a walk is needed | On any terminal resize while an agent is walking |

---

## UX Pitfalls

| Pitfall | User Impact | Better Approach |
|---------|-------------|-----------------|
| Agent starts walking the instant activity status changes | Too twitchy — agents will walk every few seconds for each tool call | Trigger walk only on major state transitions (Idle → Working, Working → Idle); not on every tool activity sub-change |
| Multiple agents walking simultaneously overlap each other mid-path | Visual chaos; sprites overwrite each other at shared buffer cells | Stagger walk start times; give walking agents priority on shared cells; or limit to one walker at a time |
| Walking agent's speech bubble stays anchored to the desk slot (old position) | Bubble appears to float disconnected from the agent | Bubble position must follow `agent.position` (the live walk position), not the slot origin |
| Filter removes agents mid-session (user switches CWD after launch) | Agent disappears unexpectedly | Filter is evaluated at startup only; do not re-filter on CWD changes during a session |
| Redesigned sprites are larger than 5×5 but label offset not updated | Labels overlap the sprite body or float too far below | `LABEL_OFFSET` constant in `office.rs` and `SPRITE_HEIGHT` in `render_speech_bubble` must be updated together with any sprite dimension change |
| New walk-to-whiteboard destination is off-screen on narrow terminals | Agent disappears off the left/right edge mid-walk | Validate all named waypoints (desk, whiteboard, meeting table, water cooler) are within `area` bounds before starting walk; skip waypoints that fall outside |

---

## "Looks Done But Isn't" Checklist

- [ ] **Walking position field:** `AgentState.position` exists and `render_agents` uses it — verify by logging position during a walk and confirming sprite follows path in `--debug` mode
- [ ] **Walk destination as slot index:** Path terminus resolves to `slots[i].sprite_x/y` at render time, not a stored `(u16, u16)` — verify by resizing terminal mid-walk and confirming agent reaches correct desk
- [ ] **EMPTY cell tint detection:** Redesigned sprites with background-colored space cells receive status tint — verify by checking all new `SpriteCell` definitions where `sym == " "` and `bg != Color::Reset`
- [ ] **Path encoding match:** `cwd_to_encoded_dir("/Users/x/my-project")` returns `"-Users-x-my-project"` — compare against live `ls ~/.claude/projects/` output
- [ ] **Filter zero-match UX:** When `--project-dir` matches no sessions, status bar shows the filtered path name, not the generic "No active agents" message — verify with a nonsense path argument
- [ ] **Speech bubble follows walker:** While an agent is walking, the speech bubble renders at the walk position, not the home desk slot — verify in `--debug` mode with a forced active speech bubble
- [ ] **Blink cycle during walk:** An agent that is mid-walk still blinks at the correct tick interval — verify by counting tick frames during a walk in `--debug` mode
- [ ] **Worktree hex suffix handling:** Project filter matches correctly when the `~/.claude/projects/` directory name includes a 4-character hex suffix — test against at least one real worktree session

---

## Recovery Strategies

| Pitfall | Recovery Cost | Recovery Steps |
|---------|---------------|----------------|
| Walking position breaks slot-index rendering | HIGH | Add `position` field to `AgentState`; refactor `render_agents` to use it; retest all render paths |
| Path encoding mismatch silently matches wrong projects | MEDIUM | Implement `cwd_to_encoded_dir`; add integration test against real `~/.claude/projects/` structure |
| EMPTY detection regression in `apply_status_tint` | MEDIUM | Update detection condition from `symbol != " "` to `symbol != " " || bg != Reset`; rerun visual tests |
| Walk path absolute coordinates stale after resize | MEDIUM | Change path storage from `Vec<(u16, u16)>` to `Vec<usize>` (slot step indices); resolve coordinates at render time |
| Speech bubble anchored to desk instead of walker | LOW | Change bubble position argument from `slot.sprite_x/y` to `agent.position.unwrap_or(slot)` |
| Filter hides all agents with no explanation | LOW | Add filter-active message to status bar; gate filter on explicit CLI flag |

---

## Pitfall-to-Phase Mapping

| Pitfall | Prevention Phase | Verification |
|---------|------------------|--------------|
| Walking position breaks slot-index coupling | Walking Animation phase — add position field first | `render_agents` uses position override; no ghost cells at desk slot during walk |
| Terminal aspect ratio distorts A* paths | Walking Animation phase — cost model design | Cardinal-only movement confirmed; paths look natural in `--debug` mode |
| Walk destination off-by-one on resize | Walking Animation phase — store slot index not coords | Resize terminal mid-walk; agent reaches correct desk |
| Path encoding breaks project filter | Project Filtering phase — implement encoding before filter logic | `cwd_to_encoded_dir` unit test + comparison against live `~/.claude/projects/` |
| EMPTY cell tint regression | Sprite Redesign phase — update `apply_status_tint` as part of redesign | Visual regression test: all visible cells (including bg-colored spaces) receive tint |
| Walk frame conflicts with blink cycle | Walking Animation phase — extend sprite selection first | Blinking works during walk in `--debug` mode; no double `render_sprite` calls per agent |
| Zero-match filter UX | Project Filtering phase — UX design before implementation | `--project-dir /nonexistent` shows "Filtering to: /nonexistent — no agents found" |
| Speech bubble detaches from walker | Walking Animation phase — bubble position derived from agent.position | Bubble follows sprite mid-walk in `--debug` mode |

---

## Sources

- Direct analysis of `/Users/ashley.rhodes/proj/scripts/learning-projects/vibe-agent-office/src/` codebase (app.rs, render/office.rs, render/sprites.rs, jsonl.rs)
- Live observation of `~/.claude/projects/` directory naming: `/Users/ashley.rhodes/proj/scripts/learning-projects/vibe-agent-office` → `-Users-ashley-rhodes-proj-scripts-learning-projects-vibe-agent-office`
- [Claude Code directory migration guide (gwpl gist)](https://gist.github.com/gwpl/e0b78a711b4a6b2fc4b594c9b9fa2c4c) — confirms `/` → `-` encoding scheme and hex suffix on worktree paths
- [pathfinding crate docs](https://docs.rs/pathfinding/latest/pathfinding/) — Rust A* implementation reference
- [Grid Engine pathfinding performance](https://annoraaq.github.io/grid-engine/p/pathfinding-performance/index.html) — cardinal vs diagonal cost tradeoffs
- [A* for 2D Grid — Different Character Sizes (Envato Tuts+)](https://code.tutsplus.com/a-pathfinding-for-2d-grid-based-platformers-different-character-sizes--cms-24912t) — notes on pathfinding with non-square movement grids
- [ratatui tachyonfx](https://github.com/ratatui/tachyonfx) — animation composition patterns for ratatui
- [std::env::current_dir Rust docs](https://doc.rust-lang.org/std/env/fn.current_dir.html) — `current_dir()` behavior and error cases

---
*Pitfalls research for: v1.1 additions — sprite redesign, A* walking animations, project directory filtering (vibe-agent-office)*
*Researched: 2026-03-14*
