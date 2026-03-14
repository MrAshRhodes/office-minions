# Phase 6: Project Directory Filter - Context

**Gathered:** 2026-03-14
**Status:** Ready for planning

<domain>
## Phase Boundary

Scope the office display to only show agents from the current working directory by default. Add --all and --project-dir flags for override behavior. Show a clear empty state when no agents match. This phase adds no render changes beyond the status bar and empty overlay — sprite and animation work is in later phases.

</domain>

<decisions>
## Implementation Decisions

### Path matching strategy
- Exact path match after canonicalization on both sides (filter path and JSONL cwd)
- Use `std::fs::canonicalize()` on both the filter directory and the cwd extracted from each JSONL file
- No prefix matching — ~/proj/my-app does NOT match ~/proj/my-app/packages/core
- Filtering happens inside `scan_claude_projects()` before the `truncate(8)` cap, so filtered-out sessions never steal desk slots
- Add a `cwd: Option<String>` field to `SessionInfo` alongside existing `project_name` (which stays as the basename for display)

### Empty state presentation
- Render the normal office background (desks, walls, floor) with a centered text overlay
- Message format: "Filtering: ~/proj/my-app" + "No agents found" + "Tip: use --all to see all projects"
- Path displayed with ~ abbreviation for home directory
- Reactive — when matching agents appear while empty state is showing, auto-transition to showing them (watcher is already running)
- Only mention --all in the hint, not --project-dir (keep it simple)

### Filter indicator (status bar)
- Subtle status bar at the bottom of the office when filtering is active
- Shows project name (basename, not full path) + live agent count: "my-app | 2 agents"
- Agent count updates live as agents appear/disappear
- Status bar is hidden when running in --all mode — office renders exactly like v1.0 with no visual changes

### CLI flag design
- `--all` flag: shows agents from all projects (v1.0 behavior)
- `--project-dir <PATH>` flag: explicit project directory override
- `--all` and `--project-dir` are mutually exclusive — error and exit with code 1 if both specified (use clap `conflicts_with`)
- `--project-dir` accepts relative paths, resolved to absolute via canonicalization
- `--project-dir` validates that the path exists on disk — error if not found (canonicalize() fails naturally)
- Default (no flags): filter using `std::env::current_dir()`, no project marker validation needed

### Claude's Discretion
- Status bar styling and exact layout within ratatui
- Empty state text positioning and styling
- Error message wording for flag conflicts and invalid paths
- How to handle JSONL files with missing/unreadable cwd (likely filter them out)

</decisions>

<specifics>
## Specific Ideas

No specific requirements — open to standard approaches

</specifics>

<code_context>
## Existing Code Insights

### Reusable Assets
- `extract_project_name_from_file()` in `jsonl.rs`: Already reads cwd from JSONL files — extend to return full path alongside basename
- `project_name_from_cwd()` in `jsonl.rs`: Extracts basename from cwd path — keep for display, add sibling for full path
- `CliArgs` struct in `app.rs`: clap derive struct — add `--all` and `--project-dir` flags here
- `AppConfig` struct in `app.rs`: Runtime config — add filter mode (cwd/all/explicit path)

### Established Patterns
- CLI args parsed via clap derive in `CliArgs`, converted to `AppConfig` in `main.rs`
- Session discovery in `scan_claude_projects()` with depth-limited recursive walk
- `SessionInfo` carries metadata per discovered session — extend with full cwd field
- Office rendering in `render/office.rs` — status bar can be added to the render pass

### Integration Points
- `scan_claude_projects()` is the filter point — add cwd matching before truncate(8)
- `App::new()` receives `AppConfig` — needs new filter mode field
- `handle_fs_event()` in app.rs creates new `AgentState` from `SessionInfo` — already uses project_name
- Office render function needs status bar widget when filter is active
- Empty state overlay renders on top of office background when agent count is 0

</code_context>

<deferred>
## Deferred Ideas

None — discussion stayed within phase scope

</deferred>

---

*Phase: 06-project-directory-filter*
*Context gathered: 2026-03-14*
