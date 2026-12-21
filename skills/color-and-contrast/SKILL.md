---
name: color-and-contrast
description: >-
  Build palettes, assign semantic color, and check contrast. Use when choosing colors, fixing accessibility, or auditing dark mode. Triggers: color, palette, contrast, dark mode, WCAG, "colors feel off".
---

# Color and Contrast

- Start in grayscale. Add **one** accent color for primary actions.
- **60/30/10:** 60% neutral, 30% secondary, 10% accent.
- Reserve a danger color for destructive actions only. If everything is red,
  nothing reads as danger.
- Test in grayscale and dark mode. Meaning must not rely on color alone.
- WCAG AA minimum: **4.5:1 for body text, 3:1 for large text**.
- Semantic color beats decorative color: success, warning, danger, info.
- Failure mode: low-contrast secondary text that looks "premium" but is unreadable.

Name semantic tokens by role (`color-action-primary`), not by appearance — token naming rules live in `design-system`.
