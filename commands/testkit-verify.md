---
description: Verify the app against its invariants and report receipts
argument-hint: [scenario or invariant]
---

Verify this application with TestKit. $ARGUMENTS

1. Run `testkit doctor` so load and process limits fit this machine.
2. Run `testkit verify` (scoped if I named a scenario/invariant).
3. For agent scenarios, perform the flow with your browser/MCP tools and
   write the declared evidence before re-running verify.
4. Report receipts by verdict. Fix app code, never invariants, and re-run
   failed scenarios first. Finish with `testkit gate`.
