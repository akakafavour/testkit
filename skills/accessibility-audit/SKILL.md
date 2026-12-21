---
name: accessibility-audit
description: >-
  Audit interfaces for WCAG 2.2 AA: contrast, keyboard, focus, screen reader, target size, motion, forms. Use before delivery or when a client needs compliance. Triggers: accessibility, WCAG, a11y, contrast, keyboard, focus, screen reader, reduced motion, audit.
---

# Accessibility Audit

## Standard
WCAG 2.2 AA — 86 testable success criteria under POUR (Perceivable, Operable,
Understandable, Robust). A is the floor; AA is the target.

## New in 2.2 — check these explicitly
- **Focus Not Obscured (2.4.11, AA):** the focused element must not be fully hidden by sticky headers, footers, banners, or overlays.
- **Focus Appearance (2.4.13, AAA):** not an AA requirement. The practical AA equivalent: indicator visible (2.4.7) + ≥ 3:1 contrast against adjacent colors (1.4.11 Non-text Contrast, AA).
- **Target size (2.5.8):** pointer targets ≥ 24 × 24 CSS px minimum (44px for touch comfort).
- **Dragging movements (2.5.7):** provide a non-drag alternative.
- **Consistent help (3.2.6):** help is in the same place across pages.
- **Redundant entry (3.3.7):** do not ask for the same information twice in a flow.
- **Accessible authentication (3.3.8):** no cognitive-function test as the only login path.

## Manual pass (do this, not just automated tools)
1. **Contrast:** body text ≥ 4.5:1; large text and UI components ≥ 3:1.
2. **Keyboard walkthrough:** tab through everything. No keyboard traps. Tab
   order follows reading order. Focus is always visible.
3. **Screen reader pass:** headings are real headings, buttons are buttons,
   images have meaningful alt text, form fields have labels.
4. **Zoom to 200%:** no content lost, no horizontal scrolling on desktop.
5. **Reduced motion:** `prefers-reduced-motion` disables non-essential motion.
6. **Forms:** labels, inline errors, error identification in text not color alone.

## Output
A table: **Criterion | Finding | Severity (blocker / major / minor) | Fix.**
Blockers ship nothing. Fix blockers first, then majors.

## Failure modes
- Relying on an automated scan — it catches roughly a third of real issues.
- Focus indicator removed with `outline: none` and not replaced.
- Color-only error states.
- Placeholder used as a label.

## Typography accessibility
- Custom fonts must support Dynamic Type / text scaling. If system text size
  increases and labels truncate instead of wrapping, it is a violation.
- Text set via `font-variation-settings` must still meet contrast and legibility
  at every axis value actually used.
- Avoid `text-wrap: balance` on body text; it is for 2–3 line headings.
- Tabular numbers (`font-variant-numeric: tabular-nums`) for stats, pricing,
  tables — not for prose.
- If animating variable-font axes, gate with `prefers-reduced-motion`.

## Icon accessibility contract (three categories)
| Category | Rule | ARIA |
|---|---|---|
| Decorative | Icon adds no meaning | `aria-hidden="true"` |
| Semantic | Icon carries meaning | `role="img"` + `aria-label` or visually hidden text |
| Interactive | Icon is the control | real `<button>`/`<a>` with accessible name; icon `aria-hidden` |

Never use icon fonts for interactive controls without the same accessible-name
contract. Never rely on color or icon alone for state.
