---
name: lifecycle-and-retention
description: >-
  Define activation, instrument events, and measure retention, funnels, cohorts, churn, resurrection, and lifecycle stages. Use when setting product metrics, analyzing drop-off, or designing retention loops. Triggers: activation, retention, churn, cohort, funnel, North Star, AARRR, event taxonomy, drop-off, DAU/MAU, habit loop, win-back, resurrection.
---

# Lifecycle & Retention

## Rule zero
Metrics are a design decision. Define the activation event before designing any
onboarding screen, and instrument events before launch. If you cannot name the
one action that predicts retention, you do not have an activation metric.

## Step 1 — Define activation
- Ask: "What did retained users do that lost users did not?"
- The activation event is a value signal, not a completion signal. "Completed
  welcome screen" is not activation.
- Track three numbers: **% of signups who reach activation**, **time to
  activation**, **steps to activation**.
- A decent onboarding completion rate can hide 30% churn at one step. Always
  track **step-by-step churn**, not only overall completion.

## Step 2 — Lifecycle stages (AARRR+)
Acquisition → Activation → Retention → Referral → Revenue → Resurrection.
Each stage has one metric, one owner, and one design surface.

## Step 3 — North Star + input metrics
One North Star (value delivered per user per week), 2–3 input metrics you can
move directly. Do not use revenue as the North Star; use the value event that
drives revenue.

## Step 4 — Event taxonomy
`object_verb` (e.g., `project_created`, `invite_sent`), with properties:
user_id, session_id, timestamp, source, plan, result. Every event must answer
a question. No event without an owner. Instrument before launch.

## Step 5 — Funnel analysis
For each step: entered, completed, dropped, time in step, reason if known.
Never report only the end-to-end rate. The step with the highest drop is the
design target.

## Step 6 — Retention curves
Plot cohort retention by day/week (D1, D7, D30; W1–W12). A curve that flattens
is the product-market fit signal; a curve that decays to zero is churn with no
core loop.
- **Habit loop:** cue → routine → reward → investment (Hook Model).
- **Fogg B=MAP:** Behavior = Motivation × Ability × Prompt. If the behavior
  does not happen, one of the three is missing.
- **Endowed progress (Nunes & Drèze, 2006):** giving a head start increases
  completion; pair with a visible checklist.
- **Goal-gradient (Hull, 1932):** effort accelerates near the goal; show
  remaining distance, not only completion.
- **Zeigarnik correction:** a 2025 meta-analysis found interrupted tasks are
  *not* remembered better than completed ones — only the **tendency to resume**
  holds. Use visible progress + resume entry, not "unfinished tasks stick in
  memory".

## Step 7 — Churn and resurrection
- Churn types: voluntary (cancel, delete), involuntary (payment failure,
  expired card), silent (no login, no event).
- Pre-churn signals: usage drop, login gap, support tickets, failed payment.
- Cancellation flow: reason capture, offer pause/downgrade, export, clear
  confirmation, no dark patterns.
- Win-back: specific reason to return, not generic "we miss you".
- Measure resurrection rate separately.

## Step 8 — Data caveats (research-backed)
- "~75% of users abandon within the first week when onboarding fails to cross
  the blank screen" — widely cited, original source not always shown; treat as
  directional.
- Retention curve flattening is a pattern from practitioner analysis (Balfour,
  Chen), not a controlled study; use as a heuristic.
- Cohort sample size matters: small cohorts produce noisy curves.

## Output
Metric definition doc (activation event, North Star, inputs), event taxonomy
table, funnel table with step drop-off, retention cohort chart, churn and
resurrection plan, and which design surface owns each metric.

## Handoff
Aha definition and friction audit live in `friction-and-aha`. Growth loops,
funnel tactics, channels, and offer ladders live in `growth-and-funnels`.
This skill owns metric definitions, event taxonomy, cohort/retention analysis,
churn, resurrection.
