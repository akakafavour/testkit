---
name: responsive-prototyping
description: >-
  Design responsive layouts that re-compose, not shrink. Use when a desktop design is squeezed into mobile. Triggers: responsive, mobile, breakpoint, "it looks bad on phone", "make it mobile".
---

# Responsive Prototyping

## Rule
Responsive is **recomposition**, not scaling. If the mobile version is the
desktop version at 50% zoom, it is wrong.

## What changes per breakpoint
- **Priority:** what drops, what reorders, what collapses.
- **Navigation:** full bar → drawer → bottom bar, depending on the task.
- **Grid:** columns → stacked; dense table → card list.
- **Type scale:** reduce steps, not the base body size.
- **Touch:** targets ≥ 44px, spacing ≥ 8px between adjacent targets.

## Rules
- Design mobile first for anything used on a phone.
- Do not hide content on mobile that the task requires.
- Do not shrink the desktop hero to fit; rewrite the hero for the phone.
- Test at 320, 375, 768, 1024, 1440.
