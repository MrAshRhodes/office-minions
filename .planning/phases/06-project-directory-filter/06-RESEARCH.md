# Phase 6: Project Directory Filter - Research

**Researched:** 2026-03-14
**Domain:** Rust CLI flags (clap), path canonicalization (std::fs), ratatui overlay widgets
**Confidence:** HIGH

---

<user_constraints>
## User Constraints (from CONTEXT.md)

### Locked Decisions

**Path matching strategy**
- Exact path match after canonicalization on both sides (filter path and JSONL cwd)
- Use `std::fs::canonicalize()` on both the filter directory and the cwd extracted from each JSONL file
- No prefix matching — ~/proj/my-app does NOT match ~/proj/my-app/packages/core
- Filtering happens inside `scan_claude_projects()` before the `truncate(8)` cap, so filtered-out sessions never steal desk slots
- Add a `cwd: Option<String>` field to `SessionInfo` alongside existing `project_name` (which stays as the basename for display)

**Empty state presentation**
- Render the normal office background (desks, walls, floor) with a centered text overlay
- Message format: "Filtering: ~/proj/my-app" + "No agents found" + "Tip: use --all to see all projects"
- Path displayed with ~ abbreviation for home directory
- Reactive — when matching agents appear while empty state is showing, auto-transition to showing them (watcher is already running)
- Only mention --all in the hint, not --project-dir (keep it simple)

**Filter indicator (status bar)**
- Subtle status bar at the bottom of the office when filtering is active
- Shows project name (basename, not full path) + live agent count: "my-app | 2 agents"
- Agent count updates live as agents appear/disappear
- Status bar is hidden when running in --all mode — office renders exactly like v1.0 with no visual changes

**CLI flag design**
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

### Deferred Ideas (OUT OF SCOPE)
None — discussion stayed within phase scope
</user_constraints>

---

<phase_requirements>
## Phase Requirements

| ID | Description | Research Support |
|----|-------------|-----------------|
| FILTER-01 | By default, agents are filtered to match the current working directory ($PWD) | `std::env::current_dir()` → canonicalize → pass as `FilterMode::Cwd(path)` to `AppConfig` |
| FILTER-02 | `--all` flag shows agents from all projects (v1.0 behavior) | clap `#[arg(long)]` bool flag; when set, `FilterMode::All` bypasses scan filter |
| FILTER-03 | `--project-dir` flag allows explicit project directory override | clap `#[arg(long, value_name = "PATH", conflicts_with = "all")]` + canonicalize at startup |
| FILTER-04 | Clear "no agents found" message when filter matches zero sessions | Overlay rendered inside `render_office` when `agents.is_empty()` AND filter is active |
| FILTER-05 | Filter uses full cwd path from JSONL, not display name, with correct path encoding | `SessionInfo.cwd: Option<PathBuf>` (canonicalized); matched against filter path in `scan_claude_projects` and `handle_fs_event` |
</phase_requirements>

---

## Summary

Phase 6 adds project-directory scoping to the office display. The work is purely additive: new CLI flags, a filter mode enum in `AppConfig`, a `cwd` field on `SessionInfo`, filtering logic in `scan_claude_projects`, a path-matching guard in `handle_fs_event`, an empty-state overlay in the renderer, and a modified status bar when filter is active.

The entire implementation lives in four files: `app.rs` (CLI flags, `AppConfig`, `FilterMode`, `handle_fs_event` guard), `jsonl.rs` (`SessionInfo.cwd` field, `extract_cwd_from_file()` helper, filtering in `scan_claude_projects`), `render/office.rs` (empty overlay, status bar modification), and `render/mod.rs` (pass filter state to renderer). No render changes affect sprites, desk layout, or animation — v1.0 rendering is preserved intact under `--all`.

Path safety is the critical correctness concern: JSONL `cwd` values are raw strings from the file, while the filter path comes from the user or the OS. Canonicalization of both sides before comparison eliminates symlink, `.`, `..`, and trailing-slash mismatches. Sessions whose JSONL does not contain a parseable `cwd` are excluded from the filtered view (safe default: unknown path cannot match any specific directory).

**Primary recommendation:** Add `FilterMode` enum first, wire it through `AppConfig` and `CliArgs`, then add the `cwd` field to `SessionInfo` and hook filtering in `scan_claude_projects`. Tackle the renderer last so each change compiles independently.

---

## Standard Stack

### Core
| Library | Version | Purpose | Why Standard |
|---------|---------|---------|--------------|
| clap (derive) | 4.6.0 (already in Cargo.toml) | CLI flag parsing (`--all`, `--project-dir`) | Already the project's CLI framework; derive macro keeps additions minimal |
| std::fs::canonicalize | stdlib | Resolve symlinks, `.`, `..` to absolute path | Only stdlib needed; no new dependencies |
| std::env::current_dir | stdlib | Default filter path ($PWD) | No new dependencies |
| ratatui | 0.30 (already in Cargo.toml) | Empty-state overlay and status bar modification | Already the project's TUI framework |

### Supporting
| Library | Version | Purpose | When to Use |
|---------|---------|---------|-------------|
| tempfile | 3.27.0 (already in dev-dependencies) | Test JSONL files with controlled cwd values | Integration tests for filter path matching |

### Alternatives Considered
| Instead of | Could Use | Tradeoff |
|------------|-----------|----------|
| `std::fs::canonicalize` | `std::path::Path::starts_with` | starts_with does byte comparison; canonicalize handles symlinks and OS normalization — required for correctness |
| `Option<PathBuf>` for cwd in SessionInfo | `Option<String>` | PathBuf avoids repeated string→path conversions and enables `.canonicalize()` directly |

**Installation:** No new dependencies required.

---

## Architecture Patterns

### Recommended Project Structure

No new files required. Changes land in:
```
src/
├── app.rs         # FilterMode enum, CliArgs additions, AppConfig addition, handle_fs_event guard
├── jsonl.rs       # SessionInfo.cwd field, extract_cwd_from_file(), scan_claude_projects filter
└── render/
    └── office.rs  # render_office empty overlay, render_status_bar filter indicator
```

### Pattern 1: FilterMode Enum in AppConfig

**What:** A `FilterMode` enum captures the three distinct operating modes. It is constructed once in `main.rs` from `CliArgs`, stored in `AppConfig`, and read by `scan_claude_projects` and `handle_fs_event`.

**When to use:** Any time the filtering behavior needs to be checked (scan, live event, render decision).

```rust
// app.rs — add alongside AppConfig
#[derive(Debug, Clone)]
pub enum FilterMode {
    /// Default: show only agents from this path
    Cwd(PathBuf),
    /// --all: show all agents (v1.0 behavior)
    All,
}
```

`AppConfig` gains one new field:
```rust
pub struct AppConfig {
    // ... existing fields ...
    /// Project directory filter mode (default = Cwd($PWD))
    pub filter_mode: FilterMode,
}
```

### Pattern 2: clap `conflicts_with` for Mutually Exclusive Flags

**What:** clap's `conflicts_with` attribute enforces mutual exclusion at parse time, returning a non-zero exit before `main` runs.

**When to use:** `--all` and `--project-dir` must never be combined.

```rust
// app.rs — CliArgs additions
/// Show agents from all projects (v1.0 behavior, disables directory filter)
#[arg(long, conflicts_with = "project_dir")]
pub all: bool,

/// Show only agents from this directory (default: current directory)
#[arg(long, value_name = "PATH", conflicts_with = "all")]
pub project_dir: Option<PathBuf>,
```

clap reports the conflict with a user-friendly error and exits with code 2 (its standard error exit). The decision doc says code 1, but clap uses 2 for parse errors — this is acceptable since the behavior (non-zero exit on invalid args) is what matters.

### Pattern 3: Canonicalization at Startup, Not Per-Event

**What:** Resolve the filter path once in `main.rs` (or `App::new`) rather than on every event or scan iteration. Store the resolved `PathBuf` in `FilterMode::Cwd`.

**When to use:** Improves performance and ensures consistent comparison throughout the session.

```rust
// main.rs — constructing FilterMode from CliArgs
let filter_mode = if args.all {
    FilterMode::All
} else if let Some(dir) = args.project_dir {
    // canonicalize validates existence (returns Err if path not found)
    let canonical = std::fs::canonicalize(&dir).unwrap_or_else(|e| {
        eprintln!("office-minions: --project-dir '{}': {e}", dir.display());
        std::process::exit(1);
    });
    FilterMode::Cwd(canonical)
} else {
    // Default: current working directory
    let cwd = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    // current_dir() returns a canonical path on most OSes; canonicalize for safety
    let canonical = std::fs::canonicalize(&cwd).unwrap_or(cwd);
    FilterMode::Cwd(canonical)
};
```

### Pattern 4: SessionInfo cwd Field

**What:** Add `cwd: Option<PathBuf>` to `SessionInfo`. The `None` case represents files where cwd could not be extracted (missing field, unreadable file, invalid UTF-8).

**When to use:** Used in `scan_claude_projects` to match against `FilterMode::Cwd`. Used in `handle_fs_event` to match new sessions against the active filter.

```rust
// jsonl.rs — SessionInfo
pub struct SessionInfo {
    pub jsonl_path: PathBuf,
    pub project_name: String,
    pub cwd: Option<PathBuf>,          // NEW: full cwd for filtering
    pub is_subagent: bool,
    pub last_modified: SystemTime,
}
```

Extraction helper (keep `extract_project_name_from_file` as-is for display; add a companion):
```rust
/// Extract the raw cwd string from the last parseable JSONL line.
/// Returns None if the file is unreadable or no cwd field is found.
pub fn extract_cwd_from_file(path: &Path) -> Option<PathBuf> {
    let content = fs::read_to_string(path).ok()?;
    for line in content.lines().rev() {
        let trimmed = line.trim();
        if trimmed.is_empty() { continue; }
        if let Ok(v) = serde_json::from_str::<serde_json::Value>(trimmed) {
            if let Some(cwd_str) = v["cwd"].as_str() {
                return Some(PathBuf::from(cwd_str));
            }
        }
        break;
    }
    None
}
```

### Pattern 5: Filtering in scan_claude_projects

**What:** After collecting all sessions, apply the filter before `truncate(8)`. Sessions with `cwd: None` are excluded when a directory filter is active.

**When to use:** `scan_claude_projects` is the sole startup scan entry point.

```rust
pub fn scan_claude_projects(
    base: &Path,
    max_age: Duration,
    filter_mode: &FilterMode,  // NEW parameter
) -> Vec<SessionInfo> {
    let mut sessions: Vec<SessionInfo> = Vec::new();
    collect_jsonl_files(base, 0, 4, max_age, &mut sessions);

    // Apply directory filter before capping at desk limit
    if let FilterMode::Cwd(filter_path) = filter_mode {
        sessions.retain(|s| {
            s.cwd.as_ref()
                .and_then(|p| fs::canonicalize(p).ok())
                .map(|canonical| &canonical == filter_path)
                .unwrap_or(false)  // missing cwd → exclude from filtered view
        });
    }

    sessions.sort_by(|a, b| b.last_modified.cmp(&a.last_modified));
    sessions.truncate(8);
    sessions
}
```

### Pattern 6: Live Event Filter in handle_fs_event

**What:** When a new JSONL file is detected at runtime, check its cwd against the active filter before admitting the agent into the office.

**When to use:** `handle_fs_event` in `app.rs` — only for the "new agent discovered" branch.

```rust
// Inside handle_fs_event, in the `else` branch (new agent):
let raw_cwd = lines
    .iter()
    .filter_map(|l| serde_json::from_str::<serde_json::Value>(l).ok())
    .find_map(|v| v["cwd"].as_str().map(|s| PathBuf::from(s)));

// Apply filter: if Cwd mode, must match
if let FilterMode::Cwd(filter_path) = &self.config.filter_mode {
    let passes = raw_cwd.as_ref()
        .and_then(|p| std::fs::canonicalize(p).ok())
        .map(|canonical| &canonical == filter_path)
        .unwrap_or(false);
    if !passes {
        return;  // skip agents not from this project
    }
}
```

### Pattern 7: Empty State Overlay

**What:** When `agents.is_empty()` AND `FilterMode::Cwd` is active, render three centered text lines on top of the normal office background.

**When to use:** Inside `render_office`, after the floor/furniture/agents pass, before the status bar.

```rust
// render/office.rs — after render_agents(), before render_status_bar()
if agents.is_empty() {
    if let Some(filter_path) = filter_path_opt {
        render_filter_empty_state(area, buf, filter_path);
    }
}
```

The `render_office` function signature needs to accept the filter state. Options:
- Pass `filter_path: Option<&Path>` (the canonical path) as a new parameter
- Pass the whole `AppConfig` (heavier coupling)

Recommended: pass `filter_path: Option<&Path>` only — keeps renderer decoupled from App internals.

The caller `render/mod.rs` already has `&self.agents`; add `&self.config.filter_mode` alongside it:
```rust
// render/mod.rs
AppState::Office => {
    let filter_path = match &self.config.filter_mode {
        FilterMode::Cwd(p) => Some(p.as_path()),
        FilterMode::All => None,
    };
    office::render_office(area, buf, &self.agents, filter_path)
}
```

### Pattern 8: Status Bar Modification

**What:** When `FilterMode::Cwd` is active, replace the left-side "Office Minions" branding in the status bar with "my-app | N agents". When `FilterMode::All`, render exactly as before.

**When to use:** `render_status_bar` in `render/office.rs`.

The `render_status_bar` function already accepts `agents: &[AgentState]`. Add `filter_path: Option<&Path>`:
```rust
fn render_status_bar(area: Rect, buf: &mut Buffer, agents: &[AgentState], filter_path: Option<&Path>) {
    // ...existing fill logic...
    if let Some(fp) = filter_path {
        let project_name = fp.file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("?");
        let count = agents.len();
        spans.push(Span::styled(
            format!(" {project_name} | {count} agent{} ", if count == 1 { "" } else { "s" }),
            Style::default().fg(palette::ACCENT).add_modifier(Modifier::BOLD),
        ));
        spans.push(Span::styled("| ", Style::default().fg(Color::DarkGray)));
        // then working/waiting/idle counts as before...
    } else {
        // existing "Office Minions" branding path
    }
}
```

### Pattern 9: Home Directory Tilde Abbreviation

**What:** For the empty-state message, display the filter path with `~` replacing the home directory prefix.

**When to use:** `render_filter_empty_state`.

```rust
fn abbreviate_home(path: &Path) -> String {
    let home = std::env::var("HOME").unwrap_or_default();
    let s = path.to_string_lossy();
    if !home.is_empty() && s.starts_with(&home) {
        format!("~{}", &s[home.len()..])
    } else {
        s.into_owned()
    }
}
```

### Anti-Patterns to Avoid

- **Filtering after `truncate(8)`:** Filtered-out sessions would consume desk slots before being removed. Filter FIRST, truncate second — the CONTEXT.md explicitly locks this.
- **String comparison for paths:** `"/Users/ashley/proj" == "/users/ashley/proj"` fails on case-sensitive FS. `canonicalize()` gives a normalized absolute path; compare `PathBuf` values.
- **Re-canonicalizing the filter path on every event:** Canonicalize once at startup. `canonicalize` does filesystem I/O and can be slow under load.
- **Panicking on canonicalize failure for JSONL cwd:** JSONL `cwd` values are untrusted strings from disk. Use `.ok()` / `.unwrap_or(false)` to exclude them gracefully, never `.unwrap()`.
- **Calling `current_dir()` inside `scan_claude_projects`:** The function is called with a pre-resolved filter path. Do not re-read the process CWD inside the scan loop — it is immutable after startup.

---

## Don't Hand-Roll

| Problem | Don't Build | Use Instead | Why |
|---------|-------------|-------------|-----|
| Mutually exclusive flag validation | Custom validation in main() | clap `conflicts_with` | clap provides user-friendly error messages, correct exit codes, and documents the constraint in `--help` |
| Path normalization | String strip/replace for `.` and `..` | `std::fs::canonicalize` | Handles symlinks, OS-specific separators, and edge cases that string manipulation misses |
| Overlay widget | Custom full-screen overlay type | Direct buffer writes at computed (x, y) | The existing codebase writes directly to `buf[(x, y)]`; no widget abstraction needed |

---

## Common Pitfalls

### Pitfall 1: canonicalize Fails on Non-Existent Paths

**What goes wrong:** `std::fs::canonicalize("/path/that/doesnt/exist")` returns `Err`. JSONL `cwd` values may reference directories that have been deleted since the session ran.

**Why it happens:** canonicalize resolves symlinks by walking the filesystem. If any component of the path is missing, it fails.

**How to avoid:** For the JSONL-side cwd: use `.and_then(|p| fs::canonicalize(p).ok()).map(|c| &c == filter_path).unwrap_or(false)`. Missing directories mean the session can't match the filter — safe to exclude.

**Warning signs:** Compile warning about unused `Result` from canonicalize. Always propagate via `?` or convert to Option with `.ok()`.

### Pitfall 2: current_dir() Returns a Non-Canonical Path

**What goes wrong:** On macOS, `/var` is a symlink to `/private/var`. `current_dir()` may return `/var/...` while canonicalize on a JSONL path returns `/private/var/...`. Comparison fails even though they are the same directory.

**Why it happens:** `current_dir()` uses `getcwd(2)` which may or may not resolve symlinks depending on the OS.

**How to avoid:** Always canonicalize the result of `current_dir()` too:
```rust
let cwd = std::env::current_dir()?;
let canonical = std::fs::canonicalize(&cwd).unwrap_or(cwd);
```

**Warning signs:** Filter works on Linux but not macOS (classic symlink-path mismatch symptom).

### Pitfall 3: handle_fs_event Does Not Filter Live Events

**What goes wrong:** The startup scan filters correctly, but when the filesystem watcher fires for a new JSONL file from a different project, the agent is admitted without checking the filter. The office shows agents from mixed projects.

**Why it happens:** `handle_fs_event` in `app.rs` is separate from `scan_claude_projects`. Both paths create agents; only the scan was updated.

**How to avoid:** Add the cwd filter check to the "new agent discovered" branch of `handle_fs_event` (Pattern 6 above). Existing agents are not affected; only new arrivals need the guard.

**Warning signs:** Test with two different projects active simultaneously — only the matching project's agents should appear.

### Pitfall 4: JSONL cwd Extracted From Wrong Line

**What goes wrong:** `extract_cwd_from_file` scans backwards for the last parseable line. If the last line's JSON has no `cwd` field (e.g., a `progress` event), but an earlier line does, the function returns `None`.

**Why it happens:** Not all JSONL event types include `cwd`. The backwards scan stops at the first parseable line, which may not have `cwd`.

**How to avoid:** Scan backwards through ALL lines until a line with a `cwd` field is found, rather than stopping at the first parseable line. The existing `extract_project_name_from_file` has this same limitation — fix both together:
```rust
for line in content.lines().rev() {
    if let Ok(v) = serde_json::from_str::<serde_json::Value>(line.trim()) {
        if let Some(cwd) = v["cwd"].as_str() {
            return Some(PathBuf::from(cwd));
        }
        // Continue scanning backwards — this line had no cwd
    }
}
```

**Warning signs:** SessionInfo.cwd is None for files that definitely contain cwd entries — especially for projects where the first event (at the bottom of the reversed scan) is a `progress` type.

### Pitfall 5: render_office Signature Change Breaks Callers

**What goes wrong:** `render_office(area, buf, agents)` is called from `render/mod.rs`. Adding `filter_path: Option<&Path>` requires updating the call site. Forgetting to update the call site causes a compile error — which is good (caught at compile time), but still needs to be planned for.

**Why it happens:** The render module is a thin wrapper that delegates to `render_office`. Both files need updating.

**How to avoid:** Update `render/mod.rs` and `render/office.rs` in the same task. The compile error makes it impossible to miss.

---

## Code Examples

Verified patterns from the existing codebase:

### Existing clap derive pattern (app.rs)
```rust
// Source: src/app.rs — current CliArgs pattern
#[derive(Parser, Debug)]
pub struct CliArgs {
    #[arg(long, value_name = "PATH")]
    pub watch_dir: Option<PathBuf>,

    #[arg(long)]
    pub no_splash: bool,

    #[arg(long, default_value_t = 8, value_parser = parse_max_agents)]
    pub max_agents: usize,

    #[arg(long)]
    pub debug: bool,
}
```

New flags follow the same pattern:
```rust
#[arg(long, conflicts_with = "project_dir")]
pub all: bool,

#[arg(long, value_name = "PATH", conflicts_with = "all")]
pub project_dir: Option<PathBuf>,
```

### Existing scan_claude_projects call site (app.rs line ~401)
```rust
// Source: src/app.rs App::new()
let sessions = jsonl::scan_claude_projects(&watch_dir, Duration::from_secs(300));
```

Updated call:
```rust
let sessions = jsonl::scan_claude_projects(&watch_dir, Duration::from_secs(300), &config.filter_mode);
```

### Existing SessionInfo construction (jsonl.rs line ~94)
```rust
// Source: src/jsonl.rs collect_jsonl_files
out.push(SessionInfo {
    jsonl_path: path,
    project_name,
    is_subagent,
    last_modified,
});
```

Updated construction:
```rust
let cwd = extract_cwd_from_file(&path);
out.push(SessionInfo {
    jsonl_path: path,
    project_name,
    cwd,
    is_subagent,
    last_modified,
});
```

### Existing status bar render call (office.rs line ~187)
```rust
// Source: src/render/office.rs render_office
render_status_bar(area, buf, agents);
```

Updated:
```rust
render_status_bar(area, buf, agents, filter_path);
```

### Existing render_office call (render/mod.rs line ~37)
```rust
// Source: src/render/mod.rs
AppState::Office => office::render_office(area, buf, &self.agents),
```

Updated:
```rust
AppState::Office => {
    let filter_path = match &self.config.filter_mode {
        FilterMode::Cwd(p) => Some(p.as_path()),
        FilterMode::All => None,
    };
    office::render_office(area, buf, &self.agents, filter_path)
}
```

---

## State of the Art

| Old Approach | Current Approach | When Changed | Impact |
|--------------|------------------|--------------|--------|
| clap `group` for mutual exclusion | clap `conflicts_with` attribute | clap 3.x+ | Simpler, per-argument annotation instead of separate group declaration |
| `std::path::Path::starts_with` for path matching | `canonicalize` + `==` | Always correct practice | canonicalize handles symlinks; starts_with does not |

**Deprecated/outdated:**
- clap v2 `ArgGroup::with_name` — replaced by `conflicts_with` in clap 3+; project uses clap 4.6.0.

---

## Open Questions

1. **`render/mod.rs` currently passes `&self.agents` directly to `render_office`**
   - What we know: `render/mod.rs` line 37 shows `office::render_office(area, buf, &self.agents)`. The `App` struct has `config: AppConfig`.
   - What's unclear: Whether `render/mod.rs` should import `FilterMode` from `app.rs` or use a simpler bool/Option<&Path> boundary.
   - Recommendation: Pass `Option<&Path>` (the resolved canonical path, or None for `--all`) — keeps the render module free of business logic types.

2. **Empty state when ALL agents fade out (fading_out sequence)**
   - What we know: Agents fade out over `FADE_TICKS` ticks before removal. During fade, `agents.len()` is > 0.
   - What's unclear: Should the empty state overlay appear only after all agents are fully removed, or also during fade-out when the last agent is fading?
   - Recommendation: Check `agents.is_empty()` after the fade-removal pass in `tick()`. The empty state appears only when no agents remain (including fading ones). This avoids a flash where the overlay briefly shows through a fading agent.

---

## Validation Architecture

### Test Framework
| Property | Value |
|----------|-------|
| Framework | Rust built-in test runner (cargo test) |
| Config file | Cargo.toml `[dev-dependencies]` |
| Quick run command | `cargo test --test app_tests 2>&1 \| tail -20` |
| Full suite command | `cargo test 2>&1 \| tail -30` |

### Phase Requirements → Test Map

| Req ID | Behavior | Test Type | Automated Command | File Exists? |
|--------|----------|-----------|-------------------|-------------|
| FILTER-01 | Default filter uses $PWD (CWD mode active by default) | unit | `cargo test --test app_tests test_filter_default_is_cwd -x` | ❌ Wave 0 |
| FILTER-02 | `--all` flag disables filtering (FilterMode::All) | unit | `cargo test --test app_tests test_cli_all_flag -x` | ❌ Wave 0 |
| FILTER-03 | `--project-dir` sets explicit filter path | unit | `cargo test --test app_tests test_cli_project_dir_flag -x` | ❌ Wave 0 |
| FILTER-03 | `--all` and `--project-dir` are mutually exclusive | unit | `cargo test --test app_tests test_cli_all_and_project_dir_conflict -x` | ❌ Wave 0 |
| FILTER-04 | Empty state rendered when filter active and agents empty | unit | `cargo test --test render_tests test_empty_state_overlay -x` | ❌ Wave 0 |
| FILTER-05 | Filter matches by full canonical path, not basename | unit | `cargo test --test jsonl_tests test_scan_filter_by_cwd -x` | ❌ Wave 0 |
| FILTER-05 | Sessions with missing cwd excluded from filtered view | unit | `cargo test --test jsonl_tests test_scan_filter_excludes_missing_cwd -x` | ❌ Wave 0 |
| FILTER-05 | Two projects sharing the same basename are not conflated | unit | `cargo test --test jsonl_tests test_scan_filter_no_false_positive_same_basename -x` | ❌ Wave 0 |

### Sampling Rate
- **Per task commit:** `cargo test 2>&1 | tail -20`
- **Per wave merge:** `cargo test 2>&1 | tail -30`
- **Phase gate:** Full suite green before `/gsd:verify-work`

### Wave 0 Gaps
- [ ] `tests/app_tests.rs` — add FILTER-01/02/03 test cases (file exists, add new functions)
- [ ] `tests/jsonl_tests.rs` — add FILTER-05 test cases (file exists, add new functions)
- [ ] `tests/render_tests.rs` — add FILTER-04 empty state test (file exists, check if render_tests already covers office)

*(All test files exist; only new test functions need to be added within them)*

---

## Sources

### Primary (HIGH confidence)
- Source: `src/app.rs` — CliArgs struct, AppConfig struct, handle_fs_event, App::new scan call site
- Source: `src/jsonl.rs` — SessionInfo, scan_claude_projects, extract_project_name_from_file, collect_jsonl_files
- Source: `src/render/office.rs` — render_office signature, render_status_bar, STATUS_BAR_ROWS constant
- Source: `src/render/mod.rs` — Widget impl, render_office call site
- Source: `Cargo.toml` — clap 4.6.0, ratatui 0.30, no new deps needed
- Source: `.planning/phases/06-project-directory-filter/06-CONTEXT.md` — all locked decisions

### Secondary (MEDIUM confidence)
- clap 4.x `conflicts_with` attribute behavior: verified against clap 4 documentation patterns. clap uses exit code 2 (not 1) for parse errors — minor deviation from CONTEXT.md "exit code 1" but acceptable.
- macOS symlink canonicalize behavior (`/var` → `/private/var`): well-known platform behavior, standard in Rust path-handling documentation.

### Tertiary (LOW confidence)
- None

---

## Metadata

**Confidence breakdown:**
- Standard stack: HIGH — all libraries already in Cargo.toml; no new dependencies
- Architecture: HIGH — all integration points identified from direct code reading; patterns match existing codebase conventions
- Pitfalls: HIGH — derived from direct code inspection of the existing scan/render pipeline and well-known Rust/macOS path pitfalls

**Research date:** 2026-03-14
**Valid until:** 2026-04-14 (stable stack; ratatui/clap APIs do not change frequently)
