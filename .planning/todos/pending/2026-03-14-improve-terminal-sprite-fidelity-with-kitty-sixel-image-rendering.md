---
created: 2026-03-14T14:14:06.985Z
title: Improve terminal sprite fidelity with kitty/sixel image rendering
area: ui
files:
  - src/render/sprites.rs
  - src/render/office.rs
  - src/main.rs
  - Cargo.toml
---

## Problem

The Phase 7 visual checkpoint showed that the current text-cell sprite renderer has hit a medium-level fidelity ceiling. The palette and silhouette issues were improved, but 7x7 sprites rendered into terminal character cells still read as tall, blocky figures rather than the richer retro pixel-art style the project is aiming for. This is a renderer limitation, not just an asset problem.

Future work should investigate whether the office scene can render higher-fidelity sprite art directly in the terminal using Kitty graphics protocol and/or Sixel, while preserving a usable fallback for plain text terminals.

## Solution

Prototype a higher-fidelity render path for agent sprites and possibly other scene elements:
- Detect terminal capabilities and support Kitty graphics protocol and/or Sixel when available
- Render sprite assets as terminal images instead of Unicode block-cell approximations
- Keep the current ratatui/text renderer as a fallback for unsupported terminals
- Evaluate whether the image render path should cover only agents first or the full office scene
- Decide how sprite assets should be stored/generated for an image-backed path and how that integrates with the current animation loop
- Verify performance, resize behavior, and compatibility on macOS Terminal.app, iTerm2, Kitty, and Linux terminals that support these protocols
