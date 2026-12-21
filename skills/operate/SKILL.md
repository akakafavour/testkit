---
name: operate
description: >-
  Watch and manage a live app across every tool the host agent can reach —
  Sentry, Supabase, Vercel, Render, Fly, Railway, GitHub CI/CD, logs, uptime,
  payments, queues, analytics — correlating evidence into TestKit receipts.
  Use when the user says "watch production", "why is it erroring", "check
  the logs", "is CI green", "manage the app", "when do we scale", or after
  any deploy or incident.
license: MIT
allowed-tools: Bash Read Grep
---

# Operate Skill (Watch, Correlate, Manage)

The host agent has the eyes and hands: browser, MCP servers, platform
CLIs, and APIs for every service the app touches. TestKit gives that
watching a memory and a consequence: every observation is correlated
against invariants and recorded as evidence, and every real incident
becomes a scenario so it can never silently recur. TestKit never
rebuilds integrations the host already has — it orchestrates through
the agent, and the platform credentials never leave the user's
machine. The cloud sandbox receives code and scenarios, never
Sentry/Supabase/Vercel keys; only redacted evidence joins a receipt.

## Step 0 — Discover the tool inventory (once, then keep it current)

Before the first watch, enumerate what this host agent can actually
reach, and record it in `.testkit/brain/tool-inventory.md`: tool,
access path (MCP / CLI / API / browser), read or read-write, and what
evidence it can produce. Map by category, not by brand — the brands
below are examples, the category is the requirement:

| Category | Examples | Evidence it produces |
|---|---|---|
| Errors | Sentry, Rollbar, Bugsnag | New error groups, first-seen release, affected users |
| Logs & traces | Platform logs, Axiom, Better Stack, OpenTelemetry | Error spikes, slow traces, request timelines |
| Database | Supabase, Postgres, Neon, PlanetScale | Slow queries, locks, connection saturation, auth errors, row counts |
| Deploys & runtime | Vercel, Render, Fly, Railway, AWS, VPS | Deploy status/time, build logs, CPU/RAM, restarts, health |
| CI/CD | GitHub Actions, GitLab CI | Pipeline status on the deployed commit, flaky jobs |
| Uptime | Health endpoint, UptimeRobot, Checkly | Availability, response time, regional failures |
| Queues & jobs | Redis/BullMQ, SQS, cron schedulers | Depth, age of oldest job, failure rate, stuck jobs |
| Payments | Stripe, Paystack, Flutterwave | Failed charges, webhook delivery, dispute rate |
| Email & messaging | Resend, SendGrid, Twilio, WhatsApp API | Bounce/complaint rate, delivery failures |
| Storage & CDN | S3, R2, Cloudflare | Bandwidth, cache hit rate, 5xx from origin |
| Product analytics | PostHog, Mixpanel, GA | Funnel breaks correlated with deploys |
| Feature flags | LaunchDarkly, Statsig, platform flags | Flag state at incident time, rollout percentage |

A category with no tool is a blind spot: name it in every report
("payments not watched — no access") and propose the cheapest way to
cover it. Never claim "everything looks fine" over unwatched
categories. Re-run discovery when the host gains tools; an unused
MCP server is wasted evidence.

## The watch loop

1. **Collect, in parallel where the host allows**, from every category
   in the inventory: latest deploy + runtime logs, database health
   and slow queries, CI on the deployed commit, new error groups and
   first-seen release, uptime/health, queue depth, payment/webhook
   failures, resource footprint against the declared envelope.
2. **Correlate on one timeline.** Align deploy time, migration time,
   CI run, first Sentry event, log spike, flag change, user reports.
   State the chain plainly: what changed, what broke, who is
   affected, since when. Distinguish observation from inference, and
   label inference as inference.
3. **Check against invariants.** For each affected invariant, run its
   scenario in the TestKit Cloud sandbox (or locally). A violated
   invariant is a `FAILED` receipt, not a vibe. Capture platform
   evidence as `agent` scenario artifacts under the evidence contract
   below.
4. **Triage and dispatch** (see `triage`). Money, auth, tenancy, and
   data loss are P0. The coding agent gets a reproduction-ready brief
   with timeline and evidence paths — not a forwarded error message.
5. **Close the loop.** After the fix deploys, re-run the scenario,
   attach the passing receipt, add any missing invariant/scenario the
   incident revealed, and append the lesson to
   `.testkit/brain/learned-rules.json`.

## Evidence contract

Every artifact written to `.testkit/evidence/` — by operate, verify,
or an `agent` scenario — carries the same fields, so any agent or
human can audit it later without the original context:

- `invariant` and `scenario` IDs; `commit` the evidence is about.
- `observed_at` (UTC) and `source` (tool + access path, e.g.
  "Sentry via MCP", "Supabase CLI", "browser").
- `observation`: what the tool actually showed, quoted or measured —
  counts, rates, timestamps, status codes. Not a paraphrase of a
  paraphrase.
- `expectation`: the invariant's declared threshold it is compared
  against.
- `verdict`: `PASSED` / `FAILED` / `NOT_PROVEN` / `BLOCKED`, and for
  BLOCKED, the exact missing access or artifact.
- Redaction statement: secrets and personal data removed before
  writing. If redaction was impossible, the artifact is not written;
  a hash and a pointer to the source system are recorded instead.

Thin evidence ("checked Sentry, looks fine") fails the contract and
the scenario is `BLOCKED`, exactly like missing evidence.

## Long-run management

- **Weekly:** gate status, open receipts by severity, error-rate and
  p95 trend, load/RAM trend against the current plan's envelope,
  queue age trend, dependency and certificate expiry, backup restore
  rehearsal (a backup never restored is `NOT_PROVEN`).
- **Monthly:** cost against budget invariant, unused resources,
  slow-query top five, flaky-scenario review, tool-inventory refresh.
- **Scaling signals** are watched here and decided in `deploy`:
  sustained envelope saturation at real traffic, p95 budget breaches
  that survive optimization, queue age growing faster than workers
  drain it, database connections or storage trending to the plan
  ceiling. One spike is weather; a trend across receipts is climate.
- **Cost is an invariant too:** bill or resource use crossing the
  declared budget is a finding with a receipt, not a surprise invoice.

## Rules

- Read-only by default. Mutating production (migrations, env changes,
  rollbacks, scaling, flag flips) needs explicit human approval for
  that action, every time.
- Evidence never contains secrets, tokens, or unredacted personal
  data. Credentials stay on the user's machine; the sandbox and the
  receipt trail get evidence, never keys.
- "Everything looks fine" requires the shipping standard: name what
  was checked, when, from which tools — and what was not checked.
