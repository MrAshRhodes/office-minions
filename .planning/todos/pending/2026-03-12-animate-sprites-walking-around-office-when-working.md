---
created: 2026-03-12T19:08:05.623Z
title: Animate sprites walking around office when working
area: ui
files:
  - src/render/sprites.rs
  - src/render/office.rs
---

## Problem

Currently agent sprites are static — they sit at their assigned desk positions and don't move. When agents have "Working" status, it would be more visually engaging and informative if their sprites could animate by walking around the office (e.g., moving between desks, the whiteboard, meeting table, or water cooler).

## Solution

Add a simple animation system for agent sprites:
- Define walking paths/waypoints within the office layout (desk → whiteboard → meeting table → back)
- When an agent has Working status, interpolate their position along a path over time using tick-based animation
- Use a small set of walking frames (2-3 frame cycle) to animate the sprite movement
- Idle/Waiting/Error agents remain seated at their desk positions
- Ensure sprites don't overlap or walk through furniture
- Consider using the existing tick/event loop timing for frame updates
