---
name: deploy
description: >-
  Deploy the app and keep deploying it safely: pre-deployment verification
  (TestKit Cloud sandbox by default, or local), continuous deployment
  pipelines with gates, migrations, canary/rollback, and evidence-based
  decisions on when to scale, cache, queue, replicate, partition, or shard.
  Use when the user says "deploy", "ship it", "put it live", "set up CI/CD",
  "test before production", "prepare for thousands of users", "when do we
  scale", "should we shard", or asks where the app should run.
license: MIT
allowed-tools: Bash Read Grep
---

# Deploy Skill (Ship, Keep Shipping, Grow)

Deployment is a verification phase, not a button. The host agent
operates the platform tools (browser, MCP, CLIs, APIs); TestKit
decides what proof is required before, during, and after every
deploy, and records it. This skill owns three things: getting the
app live, deploying continuously without breaking it, and knowing —
from receipts, not vibes — when to scale and how.

## Two modes only — the user does not size hardware

- **TestKit Cloud (design default, in build):** verification will run in a disposable cloud
  sandbox. The agent builds and orchestrates browser/MCP/platform
  tools on the user's machine; scenarios, load ramps, and browser
  checks run in the sandbox; receipts come back and the sandbox is
  destroyed. A low-end laptop is never cooked to prove a point, and
  platform credentials never enter the sandbox.
- **TestKit Local (open source):** the same engine, skills, and
  receipts on the user's machine. `testkit doctor` measures the host
  and caps load generation; runaway processes are stopped at the
  measured ceiling.

There is no VPS mode, no CI mode, and no preview mode. Vercel, Render,
Fly, Railway, a VPS, AWS — those are deploy targets, where the app
lives *after* the gate passes, and platforms the host agent watches
in `operate` mode. They are never where TestKit runs verification.

## Pre-deployment sequence (every deploy, no exceptions for P0/HIGH)

1. Verify in the cloud sandbox (or locally) on the exact commit to
   ship, including `agent` browser flows and a load ramp
   (10 -> 50 -> target users) with error-rate and p95 budgets. Stop
   the ramp at the first budget breach; that breaking point becomes
   an invariant, not a surprise.
2. `testkit gate` green on that commit. No "we will verify after
   deploy" for P0/HIGH invariants.
3. Check deploy readiness through platform evidence: env vars present
   (names only, never values in evidence), migrations reviewed,
   feature flags in their intended state, rollback path identified
   *before* it is needed.
4. Deploy to the target. Watch build logs, runtime logs, database
   state, and health endpoint through the host's tools while it lands.
5. Smoke-verify production immediately: core flows, health, error
   tracker quiet, queue draining. A failed smoke check is an
   incident: it becomes a new scenario, re-verified in the sandbox
   before redeploy — or rolled back first if users are affected.
6. Record the deploy in the receipt trail: commit, target, scenario
   results, smoke verdict. Rollback is a deploy too — verify after
   rolling back.

## Continuous deployment — the pipeline that keeps shipping safe

Set this up once, then every merge flows through it. The host agent
builds it with the platform's own tools (GitHub Actions, platform
deploy hooks); TestKit supplies the gates inside it.

1. **On every push/PR:** unit/integration tests, typecheck, lint, and
   `testkit verify` scoped to affected invariants. Fast feedback;
   failures block merge.
2. **On merge to main:** full P0/HIGH scenario set in the cloud
   sandbox on the exact merge commit, `testkit gate` as a required
   check. Red gate, no deploy — the pipeline stops itself.
3. **Migrations expand-contract, always:** add new schema, deploy code
   that reads/writes both shapes, backfill, then contract in a later
   deploy. Never a migration that breaks the currently-running code;
   rollback must remain possible at every step. Destructive migrations
   (drop column/table) require a verified backup and human approval.
4. **Progressive rollout where the platform supports it:** canary or
   percentage rollout behind a feature flag, watching error rate and
   p95 against the previous version. Breach of the declared budget
   auto-halts and rolls back; the breach becomes a receipt and a
   scenario. Where the platform has no canary, deploy off-peak with
   the smoke suite armed and rollback one command away.
5. **Post-deploy verification is part of the pipeline**, not a human
   remembering: smoke scenarios, Sentry release health, uptime check,
   queue drain — results appended to the receipt trail automatically.
6. **Secrets and config** flow from the platform's secret store only.
   Rotation is a scheduled operate task; a leaked secret is a P0
   incident (rotate first, investigate second, scenario third).

## When to scale — the evidence ladder

Never scale on a feeling, a single spike, or a competitor's blog
post. Scale when receipts show sustained pressure at real traffic,
and climb one rung at a time — each rung is cheaper and simpler than
the next, and skipping rungs buys complexity you cannot debug.

1. **Measure first.** The `operate` loop must show the bottleneck by
   name: which query, endpoint, queue, or resource, at what traffic,
   against which envelope. No named bottleneck, no scaling decision.
2. **Optimize what you have.** Index the slow query, fix the N+1,
   paginate the unbounded list, compress the payload. Most "we need
   to scale" is one missing index. Re-verify with a load ramp; the
   new breaking point is the receipt.
3. **Cache deliberately.** Read-heavy, stale-tolerant data gets a
   cache with a declared TTL and an invalidation story. Cache
   correctness is an invariant (stale money/auth data is a P0 class),
   so cache behavior gets scenarios like everything else.
4. **Scale vertically.** Bigger node/plan when CPU/RAM saturate
   sustained (not spiked) and optimization is exhausted. Cheapest
   operational move; buys real headroom. The user approves cost;
   TestKit presents the receipt trend that justifies it.
5. **Move work off the request path.** Queues and background jobs for
   anything slow, retryable, or bursty (email, media, webhooks,
   reports). Watch queue age as the invariant; workers scale
   independently of web nodes.
6. **Scale horizontally.** Stateless app nodes behind a load balancer
   when one node — however big — cannot hold target concurrency
   within p95 budget. Requires: no local session/file state, shared
   cache/queue, migrations safe under concurrent deploys. Prove it
   with a sandbox load ramp at 2-5x current peak before paying for it.
7. **Read replicas** when reads saturate the primary and read-your-
   writes consistency can be scoped (replica lag becomes a declared,
   scenario-tested invariant, especially for money and auth reads).
8. **Partition** when a single table's size hurts maintenance,
   vacuuming, or index depth — usually time- or tenant-based
   partitioning inside the same database. Still one system to operate.
9. **Shard — last, and only on proof.** Sharding is justified when a
   single database node cannot hold write throughput or data volume
   after rungs 1-8, shown by sustained receipts, not projections.
   Before sharding, require: a shard key with even distribution and
   tenant/data locality (a hot shard is worse than no shard), a plan
   for cross-shard queries and transactions (they mostly stop
   existing), resharding and backup/restore rehearsed in the sandbox,
   and invariants rewritten for the new consistency reality. If the
   team cannot operate the failure modes, the answer is a bigger
   managed database, not shards.

Every rung change is a deploy: gate green before, smoke + load proof
after, envelope and budget invariants updated in `architecture.md`,
cost delta stated to the human before approval. Scaling down is also
a decision receipts can demand — idle capacity is a budget finding.

## Rules

- Never deploy over a blocked gate; a human override is written,
  scoped, dated, and never turns a failure into a pass.
- Never put secrets in scenarios, evidence, or receipts. Reference
  env var names; the platform injects values.
- Load against production only with explicit human approval, a ramp,
  and an abort threshold. Heavy proof belongs in the cloud sandbox.
- Production mutations (migrations, scaling, flag flips, rollbacks
  beyond an armed auto-rollback) need explicit human approval for
  that action. The agent proposes with receipts; the human decides
  cost and risk.
