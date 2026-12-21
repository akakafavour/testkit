---
name: onboarding-and-activation
description: >-
  Design onboarding and activation flows for app and web: first-run, time-to-value, aha moment, checklists, wizards, permission priming, progressive profiling, trial/paywall timing, guest mode, returning users. Use when mapping onboarding or improving activation. Triggers: onboarding, first-run, activation, aha moment, time-to-value, empty state, permission priming, trial, paywall, checklist, welcome flow, signup flow.
---

# Onboarding & Activation

## Rule zero
Onboarding is not a tour. It is the shortest path from signup to the first moment
of value (the aha moment). Define the activation event before designing any screen.

## Step 1 — Define activation
- What is the first action that proves value? (first deploy, first invoice sent,
  first playlist created)
- What is the current time-to-value? What blocks it?
- What is the activation metric and the exact drop-off point?

## Step 2 — Choose the model
| Model | When | Risk |
|---|---|---|
| Checklist / setup guide | Multi-step products, B2B, complex setup | Feels like homework if not tied to value |
| Wizard / stepper | Required setup with dependencies | Long, abandonment |
| Contextual / just-in-time | Most SaaS and apps | Invisible if no guidance |
| Guided first task | Simple products | Needs a strong default state |
| Personalization quiz | Only if answers change the experience | Wasted friction if unused |
| AI do-it-for-me | When AI can prefill/generate | Must be inspectable and reversible |

Never use a feature carousel as onboarding.

## Step 3 — Flow design
One job per screen. Every step must either collect data used immediately, set up
value, or be skippable.

Sequence: value preview → minimal setup → first real action → success
confirmation → optional personalization.

- Show value before account when possible (web: try before signup; app: guest
  mode or deferred account).
- Collect only fields needed for first value; progressive profiling later.
- Smart defaults; prefill from email, domain, template, or previous choices.
- Save progress; allow skip and resume; never lose entered data.
- One primary CTA; secondary "skip" where appropriate.
- Avoid forced tours; use contextual hints at the moment of need.

## Step 4 — Permissions and notifications
- Prime before the OS/browser prompt: explain what it enables and why.
- Ask at the moment of need, not on launch.
- Handle denial: explain what is lost, link to settings.
- Notification opt-in after value, not at signup.
- Cookie/tracking consent is separate (auth-and-account-flows / interaction-patterns).

## Step 5 — Trial and paywall timing
- Start trial at the value moment, not at signup, unless card upfront is required.
- Paywall when the user hits a limit or after the aha moment.
- Show what is included, what happens at the limit, and how to upgrade.
- Allow exploring before paying when possible.

## Step 6 — App vs web
Web: value before account; magic link/passkey; browser notification/location
permission priming; cookie consent; URL state/back button; autofill; multi-step.

App: guest mode/deferred account; passkeys/biometrics; OS permission prompts;
native navigation, safe areas, bottom sheets, keyboard avoidance; push opt-in
after value; deep link from notification to the right screen; offline/interrupted
states; app store onboarding separate from in-product onboarding.

## Step 7 — Returning and re-onboarding
- Resume where left off; do not repeat onboarding.
- After major update: "what's new" focused on changed value.
- Re-engagement: show unfinished setup; one clear next step.

## States
First-run empty, loading, error, success, permission-denied, offline, skipped,
resumed, completed.

## Accessibility
Focus management per step; announce step changes; keyboard operable; screen
reader labels; respect reduced motion; no autoplay sound; text scaling.

## Metrics
Activation rate (defined event), time-to-value, step completion, drop-off per
step, skip rate, permission grant rate, trial start and conversion, day-1/7
retention. Instrument events before launch.

## Output
Onboarding map: step, job, value delivered, data collected, permission ask, skip
path, error/empty state, copy note, metric. App and web variants where they differ.

## Zeigarnik correction (important)
A 2025 meta-analysis found interrupted tasks are not remembered better than
completed ones — only the "tendency to resume" holds. Do not design checklists
around memory; design around visible progress and a resume entry.

## Lifecycle handoff
Activation definition and flow live here. Measurement, cohorts, retention
curves, churn, and resurrection live in `lifecycle-and-retention`. Notification
channels and frequency live in `notification-design`. In-product messages live
in `in-app-messaging`.

## Handoff
Aha definition, friction taxonomy, friction budget live in `friction-and-aha`.
