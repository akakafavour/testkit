---
name: system-design
description: >-
  Design the system before writing code: scale envelope, architecture shape,
  data and index design, API contracts, caching, queues, search and sorting
  algorithms, networking, deployment mechanisms (rolling, blue-green, canary),
  consistency tradeoffs, and failure modes. Use when the user says "design my
  app", "system design", "will this scale", "how should this be architected",
  or before building anything with users, money, or data that matters.
license: MIT
allowed-tools: Read Grep Bash
---

# System Design Skill (Design Before Code)

Most vibecoded apps fail on paper before they fail in production: the
data model cannot answer the main query, the hot path is O(n^2), the
deploy has no rollback, the first thousand users arrive at a design
built for ten. This skill forces the design conversation first, in
writing, with numbers — then hands `architect` decisions it can turn
into invariants, and `verify`/`deploy` budgets they must later prove
in the sandbox. Design is not bureaucracy; it is the cheapest place
to fix the most expensive bugs.

Inputs required before starting: the `interview` output (settled
decisions, users, core flows) and the `archetypes` selection (what
kind of app this is). If either is missing, run those first. Output:
`.testkit/brain/system-design.md` plus one ADR per major decision in
`.testkit/brain/decisions/`, each ADR naming the candidate invariants
it creates.

## 1. Scale envelope — estimate with the user, never size hardware

Estimate the shape of load, in ranges, with the user in the room:
registered vs daily-active users at launch and at 10x, requests per
second (average and peak — peak is usually 3-10x average), read/write
ratio, data volume and growth per month, largest single object/row,
geography of users, and the latency budget per core flow (p95 the
user will tolerate). Write the assumptions down; an estimate with
stated assumptions beats a precise number with hidden ones. This is
product arithmetic, not hardware sizing — the user never declares
RAM/CPU; `testkit doctor` and the sandbox handle machines. Design for
the 10x envelope, build for launch, and name the trigger that forces
each future step ("at ~50 writes/sec sustained, we add the queue").

## 2. Architecture shape — monolith first

Default: one deployable application, one primary database, managed
services for email/payments/storage. Split into services only when a
named force demands it: independent scaling of one hot component,
team boundaries with separate deploy cadence, hard isolation
(compliance, untrusted code), or a genuinely different runtime need.
"Microservices because big companies do" is an anti-pattern this
skill rejects in writing. Draw the component map: clients, edge/CDN,
app, workers, database, cache, queue, third parties — and every arrow
labeled with protocol, sync or async, and what happens when it fails.

## 3. Data design

Model entities and relationships before tables; name the ten queries
the product lives on and design indexes for those, not for symmetry.
Index choices are deliberate: B-tree for range/order/equality (the
default), hash for pure equality where the engine supports it, GIN
for full-text/JSONB/array containment, trigram for fuzzy substring
search, partial indexes for hot subsets (e.g. unpaid orders), unique
constraints wherever the business says "exactly once" — the database
enforces what application code forgets. Decide: soft vs hard delete,
audit/history needs, multi-tenancy shape (shared schema + tenant_id
with row-level security is the default; schema-per-tenant and
database-per-tenant need justification), ID strategy, and migration
discipline (expand-contract, see `deploy`). Partitioning when one
table's maintenance hurts; sharding last, only on sustained proof
(the `deploy` evidence ladder owns that decision). Money is integer
minor units or decimal, never float. Time is UTC stored, local
displayed.

## 4. API and contracts

Define resources, verbs, and error shapes before endpoints multiply.
Decide: REST vs RPC vs GraphQL by client needs (not fashion),
versioning strategy, pagination (cursor-based for feeds/lists that
grow; offset only for small admin tables), idempotency keys on every
mutating endpoint money or retries can reach, rate limits per actor,
auth model per surface (session cookie, bearer token, API key), and
webhook contracts in both directions (signature, replay window,
ordering). Contracts are written down and become `http` scenarios.

## 5. Caching, queues, and async work

Cache in layers, each with a declared TTL and invalidation story:
CDN/edge for public assets and pages, application cache for hot
reads, database buffer pool by index design. Stale money, auth, or
tenancy data is a P0 class — those paths cache with extreme care or
not at all, and cache behavior gets invariants. Anything slow,
retryable, or bursty leaves the request path: email, media
processing, webhooks out, reports, notifications go through a queue
with workers, retries with backoff, a dead-letter path, and queue-age
as a watched invariant. Scheduled work (cron) is designed with
overlap and missed-run behavior stated, not assumed.

## 6. Search and sorting — algorithmic design on hot paths

Name every hot path and its complexity at 10x data. Sorting is
O(n log n) in memory and an index in the database — never sort in
application code what an index can return ordered; never fetch all
rows to find ten. Watch the classic traps: N+1 queries, nested loops
over growing lists, unbounded result sets, regex over unindexed text,
counting by loading. Search design by need: exact/filtered lookup is
an index; keyword search starts with Postgres full-text (tsvector +
GIN, ranked) and trigram for typo tolerance; a dedicated engine
(Elasticsearch/OpenSearch/Typesense/Algolia class) is justified by
relevance tuning, faceting at scale, or multi-language stemming —
not by default. Ranking signals, freshness, and personalization are
product decisions recorded in the ADR; relevance quality gets
scenarios with known-answer queries.

## 7. Networking

Design the path a request travels: DNS, TLS termination, CDN,
load balancer, app, connection pool, database. State: where TLS ends,
how connections pool (pool size vs database limit is arithmetic, not
vibes), timeouts at every hop (a request must die somewhere chosen,
not hang everywhere), retries only where idempotent with backoff and
jitter, circuit breakers around third parties, and payload limits.
Real-time shape chosen deliberately: polling for simple freshness,
SSE for server-to-client streams, websockets for bidirectional —
each with reconnection and missed-message behavior designed.
Webhooks and third-party callbacks get signature verification and
replay protection in the design, not after the first forgery.

## 8. Deployment mechanisms

Choose how change reaches users: rolling (default, simple),
blue-green (instant rollback, double environment cost), canary /
percentage rollout behind feature flags (safest for risky change,
needs metrics to judge). The choice, the rollback trigger (error
rate / p95 budget breach), and the migration pattern
(expand-contract) are recorded before the first deploy; `deploy`
executes this design and `operate` watches it. Environments
(local, staging/preview, production) and config/secret flow are
named here so no one invents them during an incident.

## 9. Consistency, availability, failure modes

State the tradeoffs in plain language the user can approve: where
strong consistency is non-negotiable (money, inventory, tenancy),
where eventual is fine (feeds, counts, search index), what the app
does when the database, queue, cache, or a third party is down
(degrade, queue, read-only, honest error — never silent corruption),
and the recovery objectives: how much data loss is acceptable (RPO)
and how long down is acceptable (RTO), which size the backup/restore
design `resilience` later rehearses. Every external dependency gets
a failure row in the design: timeout, retry policy, fallback, and
the invariant that proves the behavior.

## Anti-patterns this skill blocks

- Premature microservices, premature sharding, Kubernetes for a
  landing page — complexity bought before evidence.
- Designing for imaginary scale while the launch envelope is
  unmeasured; or designing only for launch with no named 10x trigger.
- No failure plan: every arrow in the diagram assumed to work.
- Decisions made in chat and lost: if it is not an ADR with candidate
  invariants, it was not decided.
- Copying a famous company's architecture without their traffic,
  team, or budget.

## Handover

`architect` converts this design into declared invariants with
load/latency budgets; `verify` proves them in the sandbox (load
ramps at the envelope numbers, failure scenarios per dependency);
`deploy` climbs the scale ladder only when receipts demand the next
rung. A design claim that cannot become a scenario is marked as an
assumption with a review trigger, never presented as proven.
