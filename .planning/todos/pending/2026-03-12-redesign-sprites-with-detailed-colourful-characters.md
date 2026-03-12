---
created: 2026-03-12T18:45:39.928Z
title: Redesign sprites with detailed colourful characters
area: ui
files: []
---

## Problem

Current agent sprites are basic 5x5 ASCII characters. They lack personality and visual richness. The office would feel more alive and engaging with more detailed, expressive character designs inspired by retro game aesthetics (Mario/Sonic era).

## Style Reference

Top-down pixel art office scene in the style of classic 16-bit RPGs. Key visual elements:
- **Characters**: Chibi-proportioned pixel art people (~16-20px tall equivalent) with distinct hair styles, clothing, and skin tones. Visible details like ties, glasses, hair colour differentiate each agent
- **Office layout**: Multiple rooms visible — open-plan workspace with desks and monitors, a break room/kitchen area, and a meeting/lounge room with couches and bookshelves
- **Furniture**: Wooden desks with laptops/monitors, office chairs, bookshelves filled with colourful books, potted plants, vending machines, wall clocks, framed pictures
- **Colour palette**: Warm browns for wood flooring, muted tans for kitchen tiles, cool blue-grey for meeting room carpet. Rich but not oversaturated colours throughout
- **Perspective**: Isometric-ish top-down view, characters have visible heads/hair from above with front-facing features
- **Atmosphere**: Cozy, lived-in office with personality — not sterile. Plants, coffee cups, boxes, and other clutter add life

This is the target aesthetic — translate to terminal using ratatui's colour and Unicode block character capabilities.

## Solution

Upgrade sprite system to support more detailed character designs with colour:
- Move beyond plain ASCII to coloured/styled terminal characters (using ratatui's Color and Style support)
- Design larger, more expressive sprites with recognizable features (hair, clothing, accessories)
- Draw inspiration from 8/16-bit game character sprites (Mario, Sonic style proportions and charm)
- Use terminal colour capabilities (256-color or truecolor) for richer visual output
- Maintain readability at terminal scale while adding more character detail
