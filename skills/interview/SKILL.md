---
name: interview
description: >-
  Relentless decision-branch interview before invariants are declared. Use
  when the user says "I have an idea", "build me an app", "plan this feature",
  or before `architect` on any new product or major feature, and when
  requirements feel vague, contradictory, or assumed.
license: MIT
allowed-tools: Read Grep Bash
---

# Interview Skill (Settle Decisions Before Code)

Invariants declared from unexamined requirements are the self-grading
fallacy one level up: the app passes every scenario and still is not
what anyone wanted. This skill interviews the human until the decision
branches that matter are settled, then hands `architect` decisions —
not vibes — to turn into invariants.

## How to run it

1. **Batch the questions.** Ask in rounds of related questions, not one
   drip at a time. Each round: what you understood, what is still open,
   and the options with trade-offs. The human should be choosing and
   correcting, not authoring from a blank page.
2. **Walk the branches that change the build:**
   - Who exactly is the user, and what job are they hiring this for?
   - What does success look like in numbers (users, revenue, time saved)?
   - Money: who pays, how much, refunds, trials, failed payments?
   - Identity: accounts, roles, tenancy — who must never see whose data?
   - Data: what is stored, for how long, what must never be lost or leaked?
   - Time: schedules, expiries, timezones, deadlines that bite?
   - Platforms and constraints: devices, offline, budget, launch date,
     existing stack or accounts that must be reused?
   - Failure: what happens when the payment provider, email, or database
     is down — degrade, queue, or stop?
   - Explicit non-goals: what this version will NOT do.
3. **Push on contradictions and magic.** "Real-time, offline-first, and
   free to run" is three decisions pretending to be one. Name the
   tension, price each option, and make the human pick. Vague words
   ("fast", "secure", "simple", "users") get numbers or get flagged as
   unsettled.
4. **Recommend, then record.** For each branch, state your recommended
   option and why in one or two lines. The human approves, overrides,
   or defers — all three are recorded. A deferred decision is a known
   risk with an owner and a revisit trigger, not a silent assumption.
5. **Stop when branches stop changing the build.** The interview ends
   when remaining unknowns would not change invariants, data model, or
   cost. Endless interviewing is its own failure mode; say what is
   still open and what it would take to close it.

## Outputs (all in `.testkit/brain/`)

- `decisions.md` — settled decisions with rationale, deferred decisions
  with revisit triggers, explicit non-goals.
- `glossary.md` — domain terms defined once (what a "workspace",
  "client", "order", or "trial" means in this product), so every agent
  and scenario uses the same words.
- `adr/` — one short architecture decision record per expensive-to-
  reverse choice (stack, tenancy model, payments provider, hosting).
- **Candidate invariants** — every settled decision that can be violated
  in production becomes a candidate invariant for `architect` to
  declare with severity: money rules, permission rules, schedule rules,
  data rules. A decision with no candidate invariant is either cosmetic
  or not yet understood; say which.

## Rules

- Never invent answers the human did not give. Mark assumptions as
  assumptions, in writing, where the human can strike them.
- Do not start building during the interview. If the human says "just
  build it", record the unsettled branches as deferred risks and hand
  them to `architect` visibly.
- Secrets and credentials are never interview material. Ask which
  accounts exist, never for their keys.
- Re-interview when reality contradicts a decision: the record is
  updated, the affected invariants are re-declared, and scenarios are
  re-run. A stale decision record is worse than none.
