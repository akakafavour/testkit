---
name: idea-to-launch
description: >-
  The front door: conduct a product from idea to launched, operated app —
  interview, archetype, system design, invariants, build, verify, review,
  security, deploy, launch, operate. Use when the user says "build me an
  app", "I have an idea", "start a new product", "take this to launch", or
  asks what to do next on a product being built with TestKit.
license: MIT
allowed-tools: Read Grep Bash
---

# Idea-to-Launch Skill (The Conductor)

TestKit is a full idea-to-launch package, and this skill conducts it.
People jump straight into code; the conductor's job is to make design
happen first, proof happen always, and launch happen deliberately —
without loading all 80 skills at once or turning process into
theatre. One phase at a time, each phase loading only the skills it
needs, each phase ending at a gate: a decision or proof required
before advancing. State lives in `.testkit/brain/` (interview record,
system design, ADRs, architecture/invariants, phase + gate status in
`project.json`), never only in chat — any agent, any model, any host
can pick the product up mid-flight and know exactly where it stands.

## The phases

| # | Phase | Skills loaded | Gate to advance |
|---|---|---|---|
| 0 | Idea | interview, market-and-icp-research, design-research, user-research | Problem, user, and core flow stated in one page; user confirms it is worth building |
| 1 | Interview | interview | Decision branches settled or explicitly deferred; glossary written |
| 2 | Archetype | archetypes, vertical-app-patterns, surface-specific-design | App type (or blend) chosen; never-break list confirmed by user |
| 3 | System design | system-design, information-architecture, user-journey-and-service-design, auth-and-account-flows | Scale envelope, component map, data/index design, deployment mechanism, failure modes recorded as ADRs |
| 3b | Product design | typography, color-and-contrast, visual-hierarchy, spacing-and-layout, design-system, component-craft, component-library, interaction-patterns, form-design, ux-microcopy, ux-writing, accessibility-audit, responsive-prototyping, design-critic, anti-ai-tells, data-viz, mobile-platform-patterns, conversational-ui, agentic-ui (if agent product), micro-interactions, icon-system, design-psychology, section-library, screen-mapper, friction-and-aha | Design direction recorded; screens/flows mapped; accessibility and typography decisions are invariants, not taste |
| 4 | Architect | architect | Invariants declared with severities and load/latency budgets in `architecture.md`; stack chosen |
| 5 | Build | simplify, execution-patterns, tool-agnostic (+ money/identity/web-quality, cli-tools/agentic-tools/agentic-ui by product type, as surfaces appear) | Features implemented against invariants; no non-goal built without a recorded user override |
| 6 | Verify | verify, replay, triage | Scenarios green in sandbox (or local); failures replayed 3/3 and fixed in source, never in the oracle |
| 7 | Review & security | review, security | Adversarial diff review survivors resolved; security coverage ledger has no confirmed P0 open |
| 8 | Deploy | deploy, instrument, ship-gate | Gate green on exact commit; pipeline with expand-contract migrations; canary/rollback armed; app proven observable |
| 9 | Launch | launch, docs, web-quality, seo-foundation, aeo-answer-optimization, geo-generative-optimization, ai-discovery-files, conversion-copy, pricing-and-monetization, offer-and-positioning, brand-messaging, brand-identity, legal-pages, human-docs, copy-and-onboarding, onboarding-and-activation, email-design, localization | Launch checklist verdicts recorded; docs commands executed and true; analytics/deliverability proven |
| 10 | Operate | operate, compound, resilience, lifecycle-and-retention, growth-and-funnels, notification-design, in-app-messaging, unclog | Watch loop running on tool inventory; incidents become scenarios; lessons compound; restore rehearsed |

Existing projects enter at phase 4 via `adopt` (recover invariants,
baseline, ratchet) and join the same loop. A personal/single-user
archetype compresses phases 7-9 to their honest minimum — the gates
shrink, they do not vanish.

## Conducting rules

- **Never skip design to reach code.** If the user pushes to code
  during phases 0-3, show the one-page cost of skipping (the failure
  modes their archetype is known for) and let them override in
  writing; record the override as an ADR with the risk named.
- **Load skills per phase, not all at once.** Context is budget:
  the conductor names the phase, loads its skills, and unloads the
  rest. Domain skills (money, identity, web-quality) join when their
  surface appears in build, not before.
- **Parallelize by dependency, not enthusiasm.** Independent surfaces
  (frontend flow, API contract, data model) can go to parallel
  subagents once contracts are frozen at phase 4; anything touching
  shared invariants waits. Each subagent gets its phase skills, the
  relevant invariants, and a done condition stated as scenarios.
- **Gates are decisions or proofs, never vibes.** A phase gate is
  either a user decision recorded in `.testkit/brain/` or evidence:
  receipts, verdicts, executed checks. "Looks done" advances nothing.
- **The user stays in the loop at decision points** — archetype,
  scale envelope, stack, cost-bearing choices, launch — and is not
  bothered inside a phase the agent can execute.
- **Scope guards from the archetype stay armed** through build: the
  do-not-build list is checked whenever a new feature is proposed.
- **Honesty about mode:** verification runs locally in the beta
  (measured hardware caps) or in the TestKit Cloud sandbox when
  available; the conductor never claims cloud proof that did not run.

## Phase notes the conductor enforces

- **Idea/Interview:** research the problem before the solution —
  who has it, what they do today, what "working" means in numbers.
  Pricing and onboarding shape are interview questions, not launch
  surprises, when the archetype charges money or needs activation.
- **Design:** information architecture and auth flows are designed
  with the system, not after screens exist; legal pages, privacy,
  and accessibility requirements enter as invariants at phase 4
  when the archetype needs them, not as launch-week patches.
- **Build:** execution patterns stay boring — vertical slices that
  prove one flow end to end beat horizontal layers that prove
  nothing until integration week.
- **Launch/Operate:** lifecycle work (onboarding emails, retention
  checks, churn signals) is scheduled from the watch loop, and
  every incident feeds `compound` so the next product starts smarter.

## Answering "what next?"

Read `project.json` phase/gate status and the receipt ledger, then
answer in this shape: current phase, gate status, the single next
action, which skill loads for it, and what proof or decision closes
it. If state files are missing, the product is at phase 0 regardless
of how much code exists — reconstruct state via `adopt` before
pretending otherwise.
