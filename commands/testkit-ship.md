---
description: Ship only if the TestKit gate passes
argument-hint: [target]
---

Ship this change only through the TestKit gate. $ARGUMENTS

1. Run `testkit verify` for touched invariants, then `testkit gate`.
2. If blocked, stop and report the blocking receipts and the fix path.
   Do not commit, push, open/merge a PR, publish, or deploy.
3. If green, proceed with the ship step I asked for, then smoke-verify
   the deployed target and report the receipts.
