# Phase 5: Polish and Distribution - Research

**Researched:** 2026-03-13
**Domain:** Rust CLI argument parsing (clap), crates.io publishing, ratatui animation patterns
**Confidence:** HIGH

---

<user_constraints>
## User Constraints (from CONTEXT.md)

### Locked Decisions

- Crate name: `office-minions` (matches Phase 1 rename, Cargo.toml, and splash screen)
- License: MIT
- Repository: https://github.com/MrAshRhodes/office-minions
- Homepage: same as repository
- Description: "Watch your Claude Code agents work in a charming ASCII pixel-art office"
- Categories: command-line-utilities, visualization
- ROADMAP success criteria references `vibe-agent-office` — this is outdated; the correct name is `office-minions`
- Use `clap` with derive macros for argument parsing
- Flags: `--help` (auto), `--version` (auto), `--watch-dir <PATH>`, `--no-splash`, `--max-agents <N>` (hard cap 16), `--debug`
- Entry/exit animations: fade in ~1 second, fade out ~1 second using existing tinting system
- State change transitions: brief color flash/tint pulse ~0.3s on state change
- Splash-to-office transition: ~0.5s replacing hard cut

### Claude's Discretion

- Exact fade interpolation curve (linear vs eased)
- clap help text formatting and examples
- Cargo.toml keywords selection for crates.io discoverability
- Whether --debug flag uses existing `#[cfg(debug_assertions)]` mock code or a runtime flag
- Shell completion generation strategy (if any)
- Cross-platform terminal compatibility adjustments for Linux

### Deferred Ideas (OUT OF SCOPE)

None — discussion stayed within phase scope
</user_constraints>

---

<phase_requirements>
## Phase Requirements

| ID | Description | Research Support |
|----|-------------|-----------------|
| DIST-01 | Installable via `cargo install` as a single native binary | Cargo.toml package metadata section + `cargo publish` workflow; the binary target is already defined in Cargo.toml |
| DIST-02 | Works on macOS (primary) and Linux (secondary) | crossterm+ratatui provide cross-platform support natively; main compatibility risk is Rgb color on macOS Terminal.app (already known; existing palette uses Rgb extensively and has been developed on macOS) |
| DIST-03 | CLI with `--help` flag and optional `--watch-dir` override | clap 4 derive macro pattern: `#[command(version, about)]` + `Option<PathBuf>` field with `#[arg(long)]` |
</phase_requirements>

---

## Summary

Phase 5 has three separable work streams: (1) add a `clap` derive CLI struct to `main.rs` that parses flags and feeds an `AppConfig` struct into the app, (2) complete `Cargo.toml` package metadata and publish to crates.io, and (3) implement tick-based fade animations for agent entry/exit and state-change transitions by adding a `fade_progress` field to `AgentState` and adjusting the tinting path.

The codebase is already well-structured for this work. `main.rs` is a 5-line wrapper, `App::default()` will become `App::new(config)`, and the existing `apply_status_tint` function operates over `Modifier::DIM` + color — exactly the pattern used to animate opacity. No new heavy dependencies are needed beyond `clap`.

Terminal compatibility on Linux is a known safe area for ratatui+crossterm. The one real risk is macOS Terminal.app with Rgb colors, which is already in use throughout the project; users on iTerm2/Warp/kitty (the typical Claude Code audience) will not hit this issue.

**Primary recommendation:** Implement in three waves — (1) CLI struct + AppConfig wiring, (2) Cargo.toml metadata + `cargo publish --dry-run`, (3) fade animations. Each wave is independently testable and releasable.

---

## Standard Stack

### Core

| Library | Version | Purpose | Why Standard |
|---------|---------|---------|--------------|
| clap | 4.5.x | CLI argument parsing | The de-facto standard Rust CLI parser; derive macro = zero boilerplate; `--help` and `--version` generated from Cargo.toml metadata automatically |
| ratatui | 0.30 (already in project) | TUI rendering | Already in project; no change |
| crossterm | 0.28 (already in project) | Terminal backend | Already in project; cross-platform macOS/Linux |

### Supporting

| Library | Version | Purpose | When to Use |
|---------|---------|---------|-------------|
| clap feature "derive" | — | Enables `#[derive(Parser)]` | Required; add as `clap = { version = "4", features = ["derive"] }` |

### Alternatives Considered

| Instead of | Could Use | Tradeoff |
|------------|-----------|----------|
| clap derive | clap builder API | Builder is more verbose; derive is idiomatic for this size of CLI |
| clap derive | argh, bpaf | Smaller crates but less ecosystem momentum; clap is what users expect |
| Manual tick fade | tachyonfx | tachyonfx is a v2 POLISH-02 requirement, deliberately deferred; tick counting matches existing SIM_TICK pattern exactly |

**Installation:**
```bash
cargo add clap --features derive
```

Which adds to `Cargo.toml`:
```toml
clap = { version = "4", features = ["derive"] }
```

---

## Architecture Patterns

### Recommended Project Structure

No directory changes needed. All changes are in existing files:

```
src/
├── main.rs          # Add CliArgs derive struct; parse and pass AppConfig to App::new()
├── app.rs           # Add AppConfig struct; change App::default() -> App::new(config)
│                    # Add fade_progress: f32 field to AgentState
└── render/
    └── sprites.rs   # Extend apply_status_tint to accept opacity multiplier
```

### Pattern 1: clap Derive CLI Struct in main.rs

**What:** Define `CliArgs` with derive macro in `main.rs`. Parse args, build an `AppConfig`, call `App::new(config)`.

**When to use:** Always — this is the locked decision.

**Example:**
```rust
// Source: https://docs.rs/clap/latest/clap/_derive/_tutorial/index.html
use clap::Parser;
use std::path::PathBuf;

#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct CliArgs {
    /// Directory to watch for agent JSONL files
    #[arg(long, value_name = "PATH")]
    watch_dir: Option<PathBuf>,

    /// Skip splash screen (useful for tmux startup)
    #[arg(long)]
    no_splash: bool,

    /// Maximum agents to display (1–16)
    #[arg(long, default_value_t = 8,
          value_parser = clap::value_parser!(usize).range(1..=16))]
    max_agents: usize,

    /// Show demo agents even in release builds (for screenshots/demos)
    #[arg(long)]
    debug: bool,
}

fn main() -> std::io::Result<()> {
    let args = CliArgs::parse();
    let config = office_minions::app::AppConfig {
        watch_dir: args.watch_dir,      // None = use default ~/.claude/projects
        no_splash: args.no_splash,
        max_agents: args.max_agents,
        debug: args.debug,
    };
    ratatui::run(|terminal| office_minions::app::App::new(config).run(terminal))
}
```

### Pattern 2: AppConfig Struct in app.rs

**What:** A plain struct passed into `App::new()`. Replaces the compile-time `#[cfg(debug_assertions)]` toggle with a runtime `debug` field.

**When to use:** Required to receive CLI config from `main.rs`.

```rust
/// Runtime configuration from CLI args
pub struct AppConfig {
    /// Override ~/.claude/projects watch directory
    pub watch_dir: Option<PathBuf>,
    /// Skip splash screen
    pub no_splash: bool,
    /// Maximum agents to display (default 8, cap 16)
    pub max_agents: usize,
    /// Enable demo agents regardless of build mode
    pub debug: bool,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            watch_dir: None,
            no_splash: false,
            max_agents: MAX_AGENTS,
            debug: false,
        }
    }
}
```

`App::new(config)` replaces `App::default()`. `App::default()` can delegate: `App::new(AppConfig::default())`.

### Pattern 3: Tick-Based Fade Animation

**What:** Add `fade_progress: f32` (0.0 = fully transparent/entering, 1.0 = fully visible) to `AgentState`. Increment by `1.0 / FADE_TICKS` per tick in `tick()`. Apply as opacity multiplier in `apply_status_tint`.

**When to use:** For entry fade (new agent spawned) and exit fade (agent being removed).

**Key insight about terminal "opacity":** Terminals have no alpha channel. The existing approach uses `Modifier::DIM` for idle agents. For fade-in/fade-out, the pattern is:
- Map `fade_progress` to one of three discrete visual levels via `Modifier`: `DIM` (0.0–0.33), default (0.34–0.66), `BOLD` perception — but only DIM is meaningful in practice
- More practically: use `Modifier::DIM` when `fade_progress < FADE_THRESHOLD` and normal rendering otherwise

**Recommended implementation:**
```rust
// In AgentState:
pub fade_progress: f32,   // 0.0 = just spawned (fading in), 1.0 = fully visible
pub fade_out: bool,       // true = agent is exiting (counts down from 1.0 to 0.0)

// In tick():
const FADE_TICKS: f32 = 10.0; // 1 second at 10Hz
for agent in &mut self.agents {
    if agent.fade_progress < 1.0 && !agent.fade_out {
        agent.fade_progress = (agent.fade_progress + 1.0 / FADE_TICKS).min(1.0);
    }
    if agent.fade_out {
        agent.fade_progress = (agent.fade_progress - 1.0 / FADE_TICKS).max(0.0);
        // Remove when fully faded out
    }
}
// Remove agents with fade_out && fade_progress == 0.0 after the loop

// In apply_status_tint (extended signature):
// If fade_progress < 1.0, add Modifier::DIM regardless of status
// This layers on top of the existing idle DIM
```

**State change flash:** Add `flash_ticks: u8` to `AgentState`. Set to `~3` on state transition in `handle_fs_event`. Apply a brief BOLD modifier while `flash_ticks > 0` to draw the eye.

### Pattern 4: Cargo.toml Complete Metadata

**What:** Fill in all required and recommended crates.io fields.

**Source:** https://doc.rust-lang.org/cargo/reference/publishing.html

```toml
[package]
name = "office-minions"
version = "0.1.0"
edition = "2024"
rust-version = "1.86"
description = "Watch your Claude Code agents work in a charming ASCII pixel-art office"
license = "MIT"
repository = "https://github.com/MrAshRhodes/office-minions"
homepage = "https://github.com/MrAshRhodes/office-minions"
readme = "README.md"
keywords = ["tui", "claude", "agents", "ascii", "terminal"]
categories = ["command-line-utilities", "visualization"]
```

**Required for publish:** `description` and `license`. Everything else is strongly recommended for discoverability.

### Anti-Patterns to Avoid

- **Defaulting watch_dir to `~` as a string literal:** clap cannot expand `~` automatically. Compute the default in `App::new()` using `std::env::var("HOME")`, not in the clap struct.
- **Using `App::default()` for tests after the refactor:** `App::default()` should delegate to `App::new(AppConfig::default())` to keep tests working.
- **Hard-coding `MAX_AGENTS = 8` in `render_agents`:** The render function currently hard-codes `.take(8)`. With `--max-agents`, pass the configured value through or use a pub const that reflects the config.
- **`#[cfg(debug_assertions)]` for mock_tick after --debug lands:** The `mock_tick` field is currently gated; when `--debug` is a runtime flag, the field should be ungated (always present, only used when `config.debug` is true) to avoid a compile-mode mismatch.

---

## Don't Hand-Roll

| Problem | Don't Build | Use Instead | Why |
|---------|-------------|-------------|-----|
| `--help` text | Manual help printer | clap derive auto-generates from doc comments | Edge cases: wrapping, version string, flag formatting |
| `--version` string | Manual version string | `#[command(version)]` reads from Cargo.toml | Stays in sync; no drift between Cargo.toml and binary |
| Argument validation (1..=16) | Manual if-check after parse | `value_parser = clap::value_parser!(usize).range(1..=16)` | Error is emitted before `main()` body runs; proper exit code |
| crates.io publishing | Manual curl/API | `cargo publish` | Official toolchain; handles checksums, auth, yanking |

**Key insight:** clap's derive macro generates the entire help/usage system from your struct definition and doc comments. The doc comment on each field becomes its help text line. This means help quality is directly proportional to comment quality — write good doc comments on `CliArgs` fields.

---

## Common Pitfalls

### Pitfall 1: watch_dir tilde expansion

**What goes wrong:** User passes `--watch-dir ~/projects` but the binary receives the literal string `~/projects` (not expanded), which doesn't exist as a path.

**Why it happens:** Shell expansion of `~` happens in the shell before arg is passed; but if value comes from a config file or other source without shell processing, tilde is never expanded. Clap does not expand tildes.

**How to avoid:** In `App::new()`, after receiving `config.watch_dir`, call `shellexpand::tilde()` — or, simpler, document that the shell will expand it when typed interactively. The bigger risk is the default: `App::new()` must compute the default path from `std::env::var("HOME")` not from `PathBuf::from("~/.claude/projects")`.

**Warning signs:** Binary fails to find any agents when user has not set `--watch-dir` on a non-standard `$HOME`.

### Pitfall 2: MAX_AGENTS render hard-code

**What goes wrong:** `render_agents` calls `.take(8)` hard-coded, so `--max-agents 16` has no visual effect beyond 8 agents.

**Why it happens:** `MAX_AGENTS` is a `pub const` set to 8; the render function uses the literal 8 not the const.

**How to avoid:** Replace the hard-coded `8` in `render_agents` with the passed-in `max_agents` value, or always pass agents pre-truncated at `max_agents` from the call site. Also, `DESK_SLOTS` is sized for 8 — if `max_agents` > 8, a second row of slots is needed. The context says cap at 16 but notes "two rows of 8 desks is the layout limit". Desk slot expansion to 16 requires extending `desk_slots()` to return `[DeskSlot; 16]`.

**Warning signs:** `--max-agents 12` silently shows only 8 agents.

### Pitfall 3: mock_tick field behind cfg gate

**What goes wrong:** If `--debug` is implemented as a runtime flag but `mock_tick` remains `#[cfg(debug_assertions)]`, debug mode in a release binary will compile without `mock_tick` and `advance_mock_events` won't compile or will need a separate path.

**Why it happens:** Phase 2-3 used `#[cfg(debug_assertions)]` to keep demo agents out of release builds. Now `--debug` needs them in release builds too.

**How to avoid:** Remove the `#[cfg(debug_assertions)]` gate from `mock_tick` and `advance_mock_events`. Conditionally call `advance_mock_events()` based on `config.debug` or a field on `App` set from config. The mock agents can be conditionally added in `App::new()` when `config.debug` is true.

**Warning signs:** `cargo build --release` followed by `./office-minions --debug` shows no demo agents.

### Pitfall 4: Publishing name conflict

**What goes wrong:** `office-minions` may already be taken on crates.io.

**Why it happens:** crates.io names are global and first-come-first-served.

**How to avoid:** Check `https://crates.io/crates/office-minions` before running `cargo publish`. If taken, the name must change (coordinate with user). Run `cargo publish --dry-run` first — this will fail fast if the name is taken.

**Warning signs:** `cargo publish` returns "crate name already taken" error.

### Pitfall 5: Missing README.md at publish time

**What goes wrong:** `cargo publish` succeeds but crates.io shows no README.

**Why it happens:** No `README.md` file in the repo root. The `readme = "README.md"` field requires the file to exist.

**How to avoid:** Ensure `README.md` exists with at minimum: crate description, `cargo install office-minions` install command, and basic usage. This is a prerequisite Wave 0 task.

**Warning signs:** `cargo package --list` does not show `README.md` in output.

### Pitfall 6: Terminal.app RGB blinking (known issue)

**What goes wrong:** macOS's built-in Terminal.app renders Rgb colors with a blinking/glitched appearance when crossterm does not detect true color support.

**Why it happens:** crossterm does not fallback gracefully when `$COLORTERM` is not set to `truecolor`; Terminal.app does not advertise true color. This project already uses Rgb colors throughout the palette.

**How to avoid:** This is a known existing condition already present in the project. Target audience (Claude Code users) overwhelmingly uses iTerm2, Warp, or VS Code integrated terminal — all of which support true color. Document "requires a true-color terminal" in the README. Do not add COLORTERM detection code (out of scope, risk outweighs benefit).

**Warning signs:** Sprites appear blinking when run in macOS Terminal.app.

---

## Code Examples

Verified patterns from official sources:

### Complete CliArgs Struct (clap 4 derive)
```rust
// Source: https://docs.rs/clap/latest/clap/_derive/_tutorial/index.html
use clap::Parser;
use std::path::PathBuf;

#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct CliArgs {
    /// Directory to watch for Claude Code JSONL files
    /// (default: ~/.claude/projects)
    #[arg(long, value_name = "PATH")]
    watch_dir: Option<PathBuf>,

    /// Skip splash screen
    #[arg(long)]
    no_splash: bool,

    /// Maximum number of agents to display (1–16)
    #[arg(long, default_value_t = 8,
          value_parser = clap::value_parser!(usize).range(1..=16))]
    max_agents: usize,

    /// Enable demo agents (even in release builds)
    #[arg(long)]
    debug: bool,
}
```

### Cargo.toml Package Metadata
```toml
# Source: https://doc.rust-lang.org/cargo/reference/publishing.html
[package]
name = "office-minions"
version = "0.1.0"
edition = "2024"
rust-version = "1.86"
description = "Watch your Claude Code agents work in a charming ASCII pixel-art office"
license = "MIT"
repository = "https://github.com/MrAshRhodes/office-minions"
homepage = "https://github.com/MrAshRhodes/office-minions"
readme = "README.md"
keywords = ["tui", "claude", "agents", "ascii", "terminal"]
categories = ["command-line-utilities", "visualization"]
```

### Publish Workflow
```bash
# Source: https://doc.rust-lang.org/cargo/reference/publishing.html

# 1. One-time: create account at crates.io, verify email
# 2. One-time: cargo login (paste API token)
cargo login

# 3. Dry run — catches missing metadata, name conflicts, file size issues
cargo publish --dry-run

# 4. List what will be included
cargo package --list

# 5. Publish
cargo publish
```

### Fade Animation State Fields
```rust
// In AgentState — new fields for Phase 5 animation
pub fade_progress: f32,  // 0.0 = just spawned, 1.0 = fully visible
pub fading_out: bool,    // true = session ended, counting down

// In sprites.rs — extend apply_status_tint to accept fade_progress
// When fade_progress < 1.0 and !fading_out: add Modifier::DIM on top of status tint
// When fading_out and fade_progress < 0.5: add Modifier::DIM
```

### State Change Flash
```rust
// In AgentState
pub flash_ticks: u8,  // counts down from FLASH_TICKS on state change

// In tick() — decrement flash_ticks
if agent.flash_ticks > 0 { agent.flash_ticks -= 1; }

// In apply_status_tint (or render path)
// When flash_ticks > 0: apply Modifier::BOLD (brief brightness pulse)
```

---

## State of the Art

| Old Approach | Current Approach | When Changed | Impact |
|--------------|------------------|--------------|--------|
| `std::process::exit` for errors | clap auto-exits with proper code on parse failure | clap 4.x | Users see useful error messages instead of panics |
| Separate `structopt` crate | clap native derive (clap 4+) | clap 3.0 (2022) | One crate instead of two |
| `App::default()` only | `App::new(config)` pattern | Phase 5 | CLI config flows cleanly from `main.rs` to app logic |

**Deprecated/outdated:**
- `structopt`: Merged into clap 3+ as the derive feature; do not add it as a separate dependency.
- `#[cfg(debug_assertions)]` for mock agents: Will be replaced by runtime `config.debug` flag.

---

## Open Questions

1. **Does `office-minions` exist on crates.io?**
   - What we know: The name was chosen in Phase 1 for this project
   - What's unclear: Whether another crate claimed it first
   - Recommendation: Wave 0 task — check `https://crates.io/crates/office-minions` and run `cargo publish --dry-run` before any publish work

2. **Desk slot count for `--max-agents` > 8**
   - What we know: `desk_slots()` returns `[DeskSlot; 8]`; layout comment says "two rows of 8 = 16 max"
   - What's unclear: Whether the second row geometry is already correct for 8 more slots (it isn't — it handles 4 top + 4 bottom)
   - Recommendation: For `--max-agents` values > 8, either extend `desk_slots()` to return up to 16 positions (two full rows of 8 with SLOT_WIDTH adjustment), or cap visual render at 8 and show overflow in the status bar (simpler, already present in status bar as "+N more")

3. **`flash_ticks` flash implementation via Modifier**
   - What we know: Terminals render `Modifier::BOLD` as brighter text in most terminal emulators; `Modifier::DIM` dims it
   - What's unclear: Whether BOLD on already-colored Rgb cells is perceptibly different enough for a "flash" effect
   - Recommendation: Implement as DIM-removal flash (going from DIM → normal instead of normal → BOLD); this is guaranteed to be visible in all terminals that support DIM

---

## Validation Architecture

### Test Framework

| Property | Value |
|----------|-------|
| Framework | Rust built-in test harness (cargo test) |
| Config file | none (standard `tests/` integration tests + `#[test]` unit tests) |
| Quick run command | `cargo test` |
| Full suite command | `cargo test --all` |

### Phase Requirements → Test Map

| Req ID | Behavior | Test Type | Automated Command | File Exists? |
|--------|----------|-----------|-------------------|-------------|
| DIST-01 | `cargo install` produces a working binary | smoke | `cargo build --release && ./target/release/office-minions --help` | ✅ (via build) |
| DIST-02 | Binary runs on macOS and Linux | cross-platform smoke | `cargo build --release` on both platforms | manual-only (CI) |
| DIST-03 | `--help` prints usage including `--watch-dir` | unit | `cargo test -- cli_help` | ❌ Wave 0 |
| DIST-03 | `--watch-dir /custom/path` is accepted | unit | `cargo test -- cli_watch_dir` | ❌ Wave 0 |
| DIST-03 | `--max-agents 16` accepted, 17 rejected | unit | `cargo test -- cli_max_agents` | ❌ Wave 0 |
| DIST-03 | `--no-splash` skips splash state | unit | `cargo test -- cli_no_splash` | ❌ Wave 0 |
| — | Fade-in progress increments each tick | unit | `cargo test -- fade_in_progress` | ❌ Wave 0 |
| — | Fading-out agent removed at fade_progress==0.0 | unit | `cargo test -- fade_out_removal` | ❌ Wave 0 |

**Note on DIST-02:** Cross-platform testing is inherently manual or CI-based. The Validation Architecture for this requirement is: build succeeds on macOS (primary, always true), and a GitHub Actions matrix build covers Linux (or manual test on a Linux VM).

### clap Testing Pattern

clap provides a built-in testing approach via `Command::try_parse_from`:

```rust
// In tests/cli_tests.rs (Wave 0 gap)
// Source: https://docs.rs/clap/latest/clap/_derive/_tutorial/index.html
use clap::Parser;

#[test]
fn cli_help_includes_watch_dir() {
    let mut cmd = <CliArgs as clap::CommandFactory>::command();
    let help = cmd.render_help().to_string();
    assert!(help.contains("--watch-dir"), "help should mention --watch-dir");
}

#[test]
fn cli_max_agents_range_rejects_17() {
    let result = CliArgs::try_parse_from(["office-minions", "--max-agents", "17"]);
    assert!(result.is_err(), "max-agents 17 should be rejected");
}
```

**Note:** `CliArgs` must be `pub` (or in `lib.rs` accessible to tests) for integration test access. Recommend placing `CliArgs` in `main.rs` but making its fields accessible via `AppConfig` which is in `lib.rs`.

### Sampling Rate

- **Per task commit:** `cargo test`
- **Per wave merge:** `cargo test --all`
- **Phase gate:** Full suite green + `cargo publish --dry-run` succeeds before `/gsd:verify-work`

### Wave 0 Gaps

- [ ] `tests/cli_tests.rs` — covers DIST-03 CLI flag tests (help, watch_dir, max_agents, no_splash)
- [ ] `tests/app_tests.rs` extension — covers fade_in_progress and fade_out_removal tests
- [ ] `README.md` — required for `cargo publish`; must exist at repo root
- [ ] `cargo login` (one-time human step) — requires crates.io account and API token

---

## Sources

### Primary (HIGH confidence)
- https://docs.rs/clap/latest/clap/ — clap 4 API, derive macro overview
- https://docs.rs/clap/latest/clap/_derive/_tutorial/index.html — derive tutorial: default values, value_parser range, Option<PathBuf>
- https://doc.rust-lang.org/cargo/reference/publishing.html — official Cargo publish workflow, required/recommended fields
- https://doc.rust-lang.org/cargo/reference/manifest.html — rust-version field, readme auto-detection, categories/keywords constraints

### Secondary (MEDIUM confidence)
- https://rust-cli.github.io/book/tutorial/packaging.html — CLI distribution best practices; cargo install user workflow
- https://github.com/crossterm-rs/crossterm/issues/819 — macOS Terminal.app Rgb color limitation; confirmed as known issue

### Tertiary (LOW confidence)
- WebSearch aggregated: clap 4.5.x as current stable (WebSearch showed 4.5.41 as of ~March 2026; docs.rs says 4.6.0)
- WebSearch aggregated: `clap::value_parser!(usize).range(1..=16)` pattern (verified against official docs structure)

---

## Metadata

**Confidence breakdown:**
- Standard stack: HIGH — clap 4 derive is the undisputed standard; verified against official docs
- Architecture: HIGH — based on direct codebase reading + official clap/cargo docs
- Pitfalls: HIGH — based on codebase analysis (hard-coded `8`, `#[cfg(debug_assertions)]` gate) and known crossterm limitation
- Animation approach: MEDIUM — tick-based DIM is the natural extension of existing tinting; no official ratatui "fade" API exists; approach is idiomatic given the existing code

**Research date:** 2026-03-13
**Valid until:** 2026-06-13 (stable libraries; clap 4.x, cargo publish workflow stable)
