---
name: component-craft
description: >-
  Build custom UI components: shapes, masks, clipping, SVG, auto layout, and non-default component structures. Use when a component feels template-made. Triggers: component, custom shape, mask, clip path, SVG, auto layout, "make this component unique".
---

# Component Craft

## The anti-template rule
Do not use the default component shape unless the default is the right answer.
Every component needs one **decided detail**: a custom corner, a clip path, a
mask, a notch, a fold, a rhythm.

## Techniques
- **Clip-path:** polygon, ellipse, inset — for non-rectangular containers.
- **Mask:** gradient or SVG mask for fade, reveal, or organic edges.
- **Auto layout:** use it for responsive rhythm; do not absolutely position
  everything.
- **SVG:** for icons, illustrations, and custom shapes — not only icon libraries.
- **Border radius:** choose it once per system. Square, fully round, or one
  medium — not mixed randomly.

## Rules
- A custom shape must serve hierarchy or brand, not decoration.
- Do not stack masks, blurs, and shadows for no reason.
- One signature component per page is enough.

## Output
Component spec with structure, states (default, hover, focus, disabled, error),
and the custom detail.
