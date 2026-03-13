---
created: 2026-03-13T08:05:57.013Z
title: Filter agents to current project directory only
area: general
files:
  - src/main.rs
---

## Problem

When the application is run inside a Claude project directory, it currently shows agents from ALL Claude sessions across the system (all subdirectories under `~/.claude/projects/`). Users want it to only display agents that belong to the current project directory — i.e., filter the watched JSONL files to only those relevant to the project the binary was launched from.

## Solution

When launched from within a Claude project directory, detect the current project context and filter the `--watch-dir` scan to only include JSONL files/sessions associated with that specific project. This could involve:
- Detecting the current working directory and mapping it to the corresponding Claude project subdirectory
- Only monitoring/displaying agents from matching session files
- Keeping the current "show all" behavior as fallback when not in a recognized project directory
