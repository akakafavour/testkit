---
name: in-app-messaging
description: >-
  Design in-product messages: product tours, checklists, announcements, modals, banners, tooltips, hotspots, badges, surveys, NPS, upsell, support chat. Use when a product needs to communicate in-app without spam. Triggers: product tour, announcement, modal, banner, tooltip, hotspot, badge, survey, NPS, CSAT, upsell modal, upgrade prompt, in-app chat, what's new.
---

# In-App Messaging

## Rule zero
The user's current task comes first. Any in-app message that interrupts the
primary task must justify itself: urgency, consequence, or explicit user
request. Otherwise use a passive surface (banner, badge, inline hint).

## Surface selection
| Surface | Use for | Blocking? |
|---|---|---|
| Modal / dialog | High-risk confirmation, required decision, paywall at limit | Yes, sparingly |
| Banner (top/inline) | Page-level status, outage, upgrade context | No |
| Tooltip / popover | One control, one hint, moment of need | No |
| Hotspot / coach mark | Sequence of hints on a new UI | No |
| Checklist | Multi-task activation, persistent progress | No |
| Toast / snackbar | Transient confirmation | No |
| In-app chat / support | Help, feedback, human contact | No |
| Badge | Unread count, new item | No |
| Survey / NPS | Feedback, PMF | No, dismissible |
| "What's new" panel | Shipped changes | No |

## Rules per surface
- **Modal:** one at a time, no stacked modals, Escape closes, focus trap,
  return focus, never on first visit before value, never blocking a task the
  user came to do.
- **Banner:** persistent until resolved, dismissible, not for transient success.
- **Tooltip:** anchored to the element, one sentence, never for essential info,
  never the only way to discover a feature on touch.
- **Checklist:** starts with one real item already done (endowed progress) but
  not "almost complete"; most valuable tasks at start and end (users stall in
  the middle); persistent; resumable.
- **Tour:** optional, skippable, never forced; if skipped, remains available in
  help/settings (Apple rule); do not block the user's own goal (the NN/g ArcGIS
  case: require the task, let the user start navigation from the sidebar).
- **Survey/NPS:** ask after value, not on launch; one question at a time;
  dismissible; don't repeat after dismissal.

## Frequency and targeting
- Suppression rules: never show two messages on the same screen; cooldown after
  dismissal; max N messages per session/day.
- Segment by behavior and plan; show upgrade prompts at the limit, not on day 1.
- Respect notification preferences where the message is an alert.

## Copy rules
- One idea, action-oriented, plain language.
- No fake urgency, no confirmshaming, no "Are you sure you want to leave?".
- Upgrade prompts: state the limit hit, what upgrading unlocks, what happens
  at the limit, easy dismiss.

## Measurement
Impression, click, completion, dismissal, suppression, conversion. Dismissal
rate is a design signal, not just a metric.

## Failure modes
- Tour on first launch before value.
- Modal stacking.
- Tooltip as the only way to discover a feature.
- Upsell modal before the aha moment.
- NPS on launch.
- "What's new" modal that blocks the task.

## Output
Message plan per surface: trigger, audience, copy, frequency cap, suppression,
dismissal, deep link, metric.
