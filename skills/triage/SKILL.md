---
name: triage
description: >-
  Triage detected bugs, invariant failures, and security vulnerabilities into
  actionable, prioritized issues. Use when `testkit verify` uncovers findings,
  when an incident arrives from production watching, or when categorizing
  evidence receipts before routing fixes to coding agents.
license: MIT
allowed-tools: Bash Read Grep
---

# Triage Skill

Triage turns raw failure evidence into a short list of fixable,
owned, severity-ranked briefs. Its enemies are duplication (ten
symptoms, one cause, ten fix attempts), severity inflation
(everything P0 means nothing is), and briefs a coding agent cannot
act on without re-investigating.

## Procedure

1. **Ingest everything.** Read `.testkit/receipts/` and
   `.testkit/evidence/` for the run, plus any production evidence the
   `operate` loop attached (Sentry groups, log spikes, deploy times).
   Work from receipts, not from chat summaries of receipts.
2. **Cluster by root cause.** Group symptoms that share a mechanism:
   ten failing API calls from one missing migration are one finding.
   State the mechanism in one sentence; if you cannot, it is not yet
   triaged — send it to `replay` for isolation first.
3. **Classify severity by user impact, not by embarrassment:**
   - **P0 — blocks ship.** Money wrong or lost, auth bypass, tenant
     isolation breach (IDOR/cross-tenant read), data corruption or
     loss, unhandled crash on a core flow, secret exposure. Gate
     blocks immediately.
   - **HIGH — blocks ship.** Major functional regression, invariant
     violated on a secondary flow, error-rate/p95 budget breach at
     target load, missing error boundary that takes down a page.
     `FAILED` and `NOT_PROVEN` at HIGH both block the gate.
   - **MEDIUM — fix this cycle.** Degraded but usable: slow query
     inside budget but trending wrong, retry storms, noisy logs hiding
     signal, accessibility failure on a non-core screen.
   - **LOW — advisory.** Bloat, indexing suggestions, doc gaps,
     cosmetic defects. Advice without a measurement never blocks.
4. **Check for the class, not just the instance.** One IDOR means
   audit every endpoint for the same pattern before closing. One
   unhandled promise rejection means search for its siblings. Record
   the sweep in the brief, even when it finds nothing.
5. **Write the fix brief.** Every finding handed to a coding agent
   carries, in this order:
   - Invariant ID and severity; commit where it fails.
   - One-sentence mechanism (root cause, not symptom).
   - Reproduction: scenario ID or exact steps, seed/fake-now values,
     expected vs actual, evidence paths.
   - Blast radius: who is affected, since when, data at risk.
   - Fix boundary: files/surfaces in scope, what must not change,
     which invariants must still pass after.
   - Done condition: the scenario that must go green, replayed 3/3.
6. **Dispatch and track.** Route by surface (frontend, backend,
   database, infra) to the relevant coding agent or human. A finding
   is closed only by a passing receipt on the fixed commit — never by
   the fixer's say-so, never by deleting the scenario.
7. **Feed the oracle.** If triage reveals a missing invariant (the bug
   class was never declared), propose it for `architecture.md` and
   author its scenario. An incident without a new scenario is an
   incident scheduled to repeat.

## Rules

- Never downgrade severity to unblock a ship date. A human may accept
  a risk in writing, scoped and dated; the receipt still says FAILED.
- Duplicate findings merge into the earliest receipt; keep the count
  of occurrences — frequency is severity evidence.
- Security findings (auth, tenancy, secrets, injection) are P0 until
  a human with context says otherwise, and their evidence is handled
  redacted from the first minute.
