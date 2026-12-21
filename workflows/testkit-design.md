---
description: System design before code — scale envelope, data/indexes, networking, deployment mechanism, ADRs
argument-hint: [app or feature to design]
---

Design before code with TestKit. $ARGUMENTS

1. Load `interview` and `archetypes` first if their outputs are
   missing from `.testkit/brain/`; then load `system-design`.
2. Estimate the scale envelope with the user (users, RPS, data,
   read/write ratio, latency budget) — never hardware sizing.
3. Record architecture shape, data/index design, API contracts,
   caching/queues, search/sorting on hot paths, networking,
   deployment mechanism (rolling/blue-green/canary), consistency
   tradeoffs, and failure modes in `.testkit/brain/system-design.md`,
   with an ADR per major decision naming candidate invariants.
4. Hand candidate invariants and budgets to `architect`. No code
   until the design gate passes or the user overrides in writing.
