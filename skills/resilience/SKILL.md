---
name: resilience
description: >-
  Backup/restore rehearsal, dependency-failure simulation, and
  secret-rotation drills. Use when the user says "backups", "disaster
  recovery", "what if the database dies", "rotate keys", or before trusting
  the app with irreplaceable user data.
license: MIT
allowed-tools: Bash Read Grep
---

# Resilience Skill (Rehearse the Bad Day)

A backup never restored is `NOT_PROVEN`. A failover never exercised
is a hope. This skill rehearses failure on purpose — in the sandbox
or a staging copy, with synthetic or redacted data — so the first
real incident is a procedure, not an improvisation.

## Backup and restore rehearsal

1. **Declare the promise**: what is backed up (database, files,
   configuration, secrets inventory), how often, retention, and the
   recovery objectives (how much data loss, how much downtime, in
   numbers the human approved).
2. **Restore for real.** Into an isolated sandbox/staging environment,
   from the actual backup artifacts, following only the written
   runbook. Time it. Run core invariants against the restored system:
   accounts log in, money records reconcile, tenant isolation holds.
3. **Record the receipt**: backup timestamp restored, duration, data
   loss window observed, runbook gaps found. Gaps become findings with
   owners; the runbook is fixed and the rehearsal repeated.
4. **Cadence**: rehearsal repeats on a schedule (monthly default) and
   after any schema/platform change. An expired rehearsal downgrades
   the backup invariant to `NOT_PROVEN` in operate reports.

## Dependency-failure simulation

For each critical dependency (database, queue, cache, payment
provider, email, auth provider, storage), simulate its failure in
sandbox/staging and prove declared behavior:

- App degrades as designed (read-only, queued, cached, honest error)
  instead of cascading or corrupting.
- Retries are bounded with backoff; queues drain after recovery
  without duplicates (idempotency proven, see `money`).
- Health/readiness signals tell the truth during the outage
  (see `instrument`), and alerts fire to a human.
- Recovery is verified: state reconciles after the dependency returns,
  with no manual database surgery required — or the surgery is in the
  runbook and rehearsed.

## Secret-rotation drill

- Inventory secrets by name, owner, and where each is consumed
  (never values in evidence or docs).
- Rotate one non-critical secret end to end following the runbook:
  issue new, deploy, verify, revoke old, confirm old is dead.
- A leaked-secret playbook exists: rotate first, scope exposure from
  logs, notify per policy, then write the scenario that prevents
  recurrence.

## Rules

- Rehearsals never touch production data or production credentials.
  Restored data is synthetic/redacted or access-controlled staging.
- Failure simulation against production requires explicit human
  approval, a bounded blast radius, and an abort plan — default is
  sandbox/staging, always.
- Resilience findings are severity-ranked like bugs: an unrestorable
  backup for irreplaceable data is P0, however green everything else
  looks.
