---
name: interaction-patterns
description: >-
  Design app and web interaction patterns beyond components: search, filters, tables/data grids, bulk actions, undo, keyboard shortcuts, command palette, drag-drop, overlays taxonomy, state model (empty/loading/error/offline), notifications, settings, consent UI, URL/back state. Use when a flow feels incomplete or inconsistent. Triggers: search, filter, table, data grid, bulk actions, undo, keyboard shortcut, command palette, drag and drop, notifications, settings, empty state, loading state, error state, offline, consent UI.
---

# Interaction Patterns

## Rule zero
Every view has more than one state. Design the full state model before the happy
path.

## State model (mandatory)
For every view/component define:
- Empty/first-run, cleared empty, no-results.
- Loading (skeleton for known shape; progress for unknown; optimistic where safe).
- Partial (some data loaded; progressive).
- Error (inline, page, toast; recovery action; preserve input).
- Offline (cached data, queued actions, clear indicator, retry).
- Permission-denied (explain, link to settings).
- Success, disabled, read-only.
No spinner-for-everything; match skeleton/progress to known/unknown.

## Overlays taxonomy
| Overlay | Use for | Don't use for |
|---|---|---|
| Dialog/modal | Blocking decision, focused task | Everything; complex multi-step |
| Popover | Contextual actions/details | Destructive confirmation (use dialog) |
| Tooltip | Short hint | Essential info; touch-only |
| Drawer/sheet | Side task, filters, details | Primary navigation on mobile |
| Banner | Page-level status | Transient success |
| Toast | Transient feedback | Errors that need action |
Focus trap for modal; return focus; Escape; no stacking; scroll lock.

## Search and filter
- Search: input, suggestions, recent, clear, loading, error, no-results recovery,
  keyboard navigation.
- Filters: visible applied filters, clear all, counts, URL state, mobile bottom
  sheet with visible trigger.
- Keep shareable state in URL.
- Don't hide filters without visible access; don't reset filters unexpectedly.

## Tables and data grids
- Sorting; pagination vs infinite scroll by task; virtualization for large sets.
- Sticky header; column resize if needed; row selection; bulk actions.
- Empty/loading/error states; responsive: cards on mobile, not horizontal scroll
  unless necessary.
- Accessibility: table semantics, sortable headers, keyboard nav, focus.
- Bulk: select all vs page, partial selection, destructive confirm, undo.
- Undo: for reversible/destructive actions; toast undo; time window; don't rely
  only on confirm dialog.

## Keyboard and command
- Document shortcuts; don't override browser/system shortcuts.
- Command palette (⌘K/Ctrl+K): search actions, recent, keyboard nav; accessible.
- Focus visible; logical tab order; skip links; no traps.
- Shortcuts discoverable via menu/tooltip/help.

## Drag and drop
Affordance; keyboard alternative (move up/down/menu); drop targets; undo; never
sole method for critical tasks. Auto-scroll; preview; cancel; accessibility
announcements.

## Notifications and preferences
- In-app vs push vs email; transactional vs marketing.
- Notification center; grouping; badges; dismissal; deep link to item.
- Preferences: categories, frequency, channels; unsubscribe; do not disturb.
- Permission priming; respect OS settings; no spam.
- Accessibility: announcements, not color-only.

## Settings and preferences IA
Group by user task; search if many; defaults; save state; dirty warning; reset;
dangerous zone separated. Account deletion, privacy, permissions, integrations.

## Consent and privacy UI
Cookie/tracking consent: reject as easy as accept; granular; remember; no dark
patterns. Privacy settings; data export/deletion; consent logs. Legal text in
`legal-pages`; UI here / `auth-and-account-flows`.

## URL and browser state
Shareable URLs; back/forward works; refresh preserves state where expected.
Deep links; route transitions respect direction; focus management. Don't lose
unsaved changes on navigation; warn/preserve.

## Output
Interaction spec per flow: state matrix, overlay decisions, keyboard map,
search/filter behavior, table behavior, notification plan, settings IA, consent
plan, URL/back behavior.
