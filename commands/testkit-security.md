---
description: Coverage-ledger security audit with verdicts and scenarios
argument-hint: [surface or area]
---

Audit this app's security with TestKit. $ARGUMENTS

1. Load the `security` skill (and `identity` for auth/tenancy sweeps).
2. Run `testkit map` and build the surface ledger: routes, webhooks,
   uploads, jobs, integrations, trust boundaries.
3. Hunt by attack class; verdict every candidate confirmed,
   needs-validation, or rejected with the disproof recorded.
4. Prove confirmed findings safely with synthetic accounts in the
   sandbox or locally. Turn each into a permanent scenario.
5. Report coverage: surfaces x classes checked, blind spots named.
   Confirmed P0/HIGH blocks the gate.
