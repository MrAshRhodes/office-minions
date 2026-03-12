---
created: 2026-03-12T18:45:39.928Z
title: Redesign sprites with detailed colourful characters
area: ui
files: []
---

## Problem

Current agent sprites are basic 5x5 ASCII characters. They lack personality and visual richness. The office would feel more alive and engaging with more detailed, expressive character designs inspired by retro game aesthetics (Mario/Sonic era).

## Solution

Upgrade sprite system to support more detailed character designs with colour:
- Move beyond plain ASCII to coloured/styled terminal characters (using ratatui's Color and Style support)
- Design larger, more expressive sprites with recognizable features (hair, clothing, accessories)
- Draw inspiration from 8/16-bit game character sprites (Mario, Sonic style proportions and charm)
- Use terminal colour capabilities (256-color or truecolor) for richer visual output
- Maintain readability at terminal scale while adding more character detail
