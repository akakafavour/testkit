---
description: Run the pre-deployment phase in the TestKit Cloud sandbox (or locally), then deploy
argument-hint: [target]
---

Run the TestKit pre-deployment phase using the deploy skill. $ARGUMENTS

1. Verify the exact commit to ship in the TestKit Cloud sandbox
   (default) or locally: full suite, browser agent flows, and a load
   ramp with abort thresholds. Heavy proof runs in the sandbox, never
   by overloading this machine. There is no VPS, CI, or preview mode.
2. `testkit gate` must be green on that commit before deploying.
3. Deploy to the target (Vercel/Render/VPS/AWS — where the app lives,
   not a TestKit mode), correlate platform evidence (build/runtime
   logs, database, migrations, env names), and smoke-verify
   production. Report receipts with the deploy.
