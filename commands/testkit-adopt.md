---
description: Bring this existing project under TestKit governance
argument-hint: [focus area]
---

Adopt this existing project into TestKit using the adopt skill. $ARGUMENTS

1. Run `testkit doctor` and `testkit init` if `.testkit/` is missing.
2. Run `testkit map`, then the agent tour, and reconcile the two witnesses.
3. Recover the hard invariants this app already claims (money, tenancy,
   permissions, schedules, data integrity) into
   `.testkit/brain/architecture.md`, marked `recovered` pending my sign-off.
4. Author scenarios for the highest-risk invariants and run a baseline
   `testkit verify`. Report findings by severity; do not edit app code yet.
