---
name: instrument
description: >-
  Prove the app emits logs, errors, metrics, and health signals worth
  watching. Use when the user says "add logging", "set up Sentry", "we can't
  see what's happening in production", before launch, or when `operate`
  reports blind spots.
license: MIT
allowed-tools: Bash Read Grep
---

# Instrument Skill (No Blind Apps)

`operate` can only watch what the app emits. An app with no structured
logs, no error reporting, and no health signal is blind, and every
"production looks fine" about it is fiction. This skill proves the
emission side before launch and after major changes; a blind app
blocks deploy the way `NOT_PROVEN` blocks the gate.

## What must be emitted (declare per app, then prove)

1. **Structured logs.** Machine-readable (JSON or key=value), one event
   per significant action, with timestamp, level, service, environment,
   release/commit, and a correlation/request ID that follows a request
   across services and jobs. Human sentences alone are not logs.
2. **Error reporting.** Unhandled exceptions and rejected promises
   captured to the error tracker (Sentry-class) with release tags,
   environment, and breadcrumbs — proven by deliberately throwing in
   staging/sandbox and watching the event arrive, tagged correctly.
3. **Health endpoint.** Liveness and readiness distinguished: process
   up vs dependencies reachable (database, queue, cache). Cheap,
   unauthenticated-safe (no internal detail leaked), and wired to
   uptime checks.
4. **Golden-signal metrics.** Latency (p50/p95 per core endpoint),
   traffic, error rate, saturation (CPU/RAM/connections/queue depth)
   — emitted where `operate` can read them, with dashboards or queries
   recorded in the tool inventory.
5. **Business-critical events.** Payments, signups, entitlement
   changes, and job failures emit explicit events, so money and
   identity invariants have witnesses outside the database.
6. **Audit trail.** Admin actions, permission changes, and data
   exports are logged with actor and target, retained per policy.

## Proof scenarios

- Throw a controlled error → appears in tracker with correct release,
  environment, correlation ID; alert route fires to the declared
  channel (test the alert, not just the capture).
- Kill a dependency in sandbox (database down, queue down) → health
  readiness fails honestly, logs name the dependency, app degrades as
  declared instead of cascading.
- Trace one request end to end by correlation ID across web, worker,
  and database logs.
- Log hygiene scan: no secrets, tokens, passwords, or personal data in
  sampled logs; log volume/cost inside the declared budget.

## Rules

- Instrumentation is verified, not installed-and-assumed. A Sentry SDK
  with a wrong DSN is a blind app with extra steps; the throw-test
  receipt is the proof.
- Sampling and retention are declared decisions (cost vs visibility),
  recorded with the budget invariant.
- Alerts must be actionable and owned; an alert nobody receives is
  decoration. Alert fatigue is triaged like a bug.
- Evidence from instrumentation follows the operate evidence contract:
  redacted, sourced, timestamped.
