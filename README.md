# Office Minions

Watch your Claude Code agents work in a charming ASCII pixel-art office.

Each running Claude Code agent appears as an animated character at a desk. Characters
change pose and tint based on what their agent is currently doing — reading files,
writing code, running tools, or sitting idle.

<!-- Screenshot will be added once the tool is stable -->

## Install

```
cargo install office-minions
```

## Usage

```
office-minions [OPTIONS]

Options:
  --watch-dir <PATH>    Directory to watch for agent JSONL files
                        (default: ~/.claude/projects)
  --no-splash           Skip the splash screen (useful for tmux startup)
  --max-agents <N>      Maximum number of agents to display, 1-16
                        (default: 8)
  --debug               Show demo agents even in release builds
  --help                Print help
  --version             Print version
```

## Requirements

Requires a true-color terminal (iTerm2, Warp, kitty, VS Code terminal, Alacritty).
macOS Terminal.app may display color artifacts due to its lack of true-color support.

## How It Works

Office Minions monitors `~/.claude/projects/` for JSONL transcript files written by
Claude Code. Each file corresponds to a running agent session. The tool reads the
most recent event in each file to determine what the agent is currently doing, then
renders an animated character at a desk in the office view:

- Reading files: character leans toward screen
- Writing or editing: character types actively
- Running tools or bash commands: character looks busy
- Idle or waiting: character sits relaxed

The office layout scales with your terminal window. If the window is too small, a
message prompts you to resize.

## Platforms

- macOS (primary): developed and tested on macOS with iTerm2 and Warp
- Linux (secondary): supported via ratatui and crossterm cross-platform backends

## License

MIT
