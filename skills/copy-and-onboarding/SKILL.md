---
name: copy-and-onboarding
description: >-
  Write product microcopy, onboarding flows, empty states, errors, and confirmations. Use when interface text feels generic or AI-written. Triggers: microcopy, onboarding, error message, empty state, "what should this say", "copy feels off".
---

# Copy and Onboarding

## The four silent questions
Every line of interface text answers: **What happens next? Can I undo this?
Is this safe? Will I lose my work?** If a line answers none of them, delete it.

## Banned copy
- "Supercharge your workflow — seamlessly."
- "Build the future of work."
- "Get started" as the only CTA (use the action: "Create account", "Start free trial").
- "Oops! Something went wrong." (say what, say how to fix).
- "All files processed locally in your browser" unless that is the actual job.
- Performative section labels: "Field notes", "Quietly trusted by".

## Patterns
- **Error:** what happened · why · how to fix. Name the field or object.
- **Empty state:** what would be here · how to start · one action.
- **Confirmation:** state the consequence before the irreversible action.
- **Onboarding:** one job per screen. No feature tour. Show the value by
  letting the user do the first real thing.
- **Button:** an action verb, never "OK", "Submit", "Click here".
- **Input-agnostic:** "Select", not "click" or "tap".

## Tone
Plain, specific, human. No exclamation marks. No blame. No drama.

## Boundary with ux-microcopy
Single strings → load `ux-microcopy`. Multi-step flows and screens →
stay here. Do not duplicate the single-string rules; call them.

## Boundary with onboarding-and-activation
This skill owns the wording. Flow architecture, activation model, permissions,
trial timing, and metrics belong to `onboarding-and-activation`. Do not design
the flow here; call that skill.

## Boundary with in-app-messaging
Onboarding copy and flows live here. Tours, modals, banners, tooltips, surveys,
NPS, and upsell messages live in `in-app-messaging` and `notification-design`.
