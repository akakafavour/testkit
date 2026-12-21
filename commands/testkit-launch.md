---
description: Pre-launch readiness check with verdicts per item
argument-hint: [launch date or surface]
---

Check launch readiness with TestKit. $ARGUMENTS

1. Load the `launch` skill (plus `instrument` and `money`/`identity`
   where they apply).
2. Prove analytics events, email deliverability (SPF/DKIM/DMARC),
   domain/TLS, privacy/deletion paths, support and alerting, capacity
   ramp, and rollback — with evidence, not assertions.
3. Report each item PASSED, NOT_PROVEN, or deferred with a named risk
   owner. Launch blockers were declared in advance; advisories are
   listed separately.
4. Finish with `testkit gate` on the launch commit.
