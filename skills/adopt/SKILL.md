---
name: adopt
description: >-
  Bring an existing project under TestKit governance without rewriting it.
  Use when the user says "add TestKit to this project", "test my existing
  app", "I already built this, is it production ready", or when TestKit is
  installed into a codebase that already has users, data, or deploys.
license: MIT
allowed-tools: Bash Read Grep
---

# Adopt Skill (Existing Projects)

TestKit is an enhancer for people who already code, not only a Day-0
system. Adoption is observation first, judgement second, change last.

## Workflow

1. **Ground without touching.** Run `testkit init` and `testkit doctor`.
   Init only adds `.testkit/` and `TESTKIT.md`; it never edits app code,
   and the measured host profile decides how hard verification may push
   this machine.
2. **Map before judging.** Run `testkit map`, then the agent tour
   (`testkit map --agent-brief`). Reconcile the two witnesses. The map —
   routes, screens, jobs, models, integrations — is the inventory of what
   must eventually be watched.
3. **Recover the invariants.** Read the README, schema, migrations, auth
   code, billing code, existing tests, and recent incidents. Draft the
   hard invariants the app already *claims* to uphold (money, tenancy,
   permissions, schedules, data integrity) into
   `.testkit/brain/architecture.md`. Mark every invariant `recovered`
   until the human signs it off; never invent a rule the product does not
   intend, and never silently bless current behaviour as correct.
4. **Baseline, do not block.** Author scenarios for the highest-risk
   invariants first. The first `testkit verify` run is a baseline:
   failures are findings about the existing app, recorded as receipts,
   triaged by severity — not a reason to stop all other work.
5. **Ratchet.** From adoption day, no *new* P0/HIGH failure may ship, and
   every touched surface gains a scenario. Pre-existing failures are
   burned down in severity order. The gate enforces the ratchet.
6. **Existing tests stay.** TestKit scenarios complement the project's
   unit/integration suite; they do not replace it. Where an existing test
   already proves an invariant, wrap it as a `process` scenario instead
   of duplicating it.
