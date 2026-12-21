---
name: replay
description: >-
  Deterministically reproduce and replay a bug or invariant violation from
  captured evidence. Use when reproducing a bug reported in
  `.testkit/receipts/`, confirming a fix before and after, isolating
  intermittent race conditions, or turning a production incident into a
  permanent scenario.
license: MIT
allowed-tools: Bash Read Grep
---

# Replay Skill

A bug you cannot reproduce is a rumor. Replay converts captured
evidence into a deterministic harness that fails on demand, so fixes
are proven against the failure itself — not against a description of
it. Replay runs without model tokens wherever the scenario kind
allows (`process`, `http`, `load`); `agent` replays re-drive the host
tools from the recorded brief.

## Procedure

1. **Rebuild the crime scene.** From the receipt and evidence, restore
   the exact conditions: commit, seed data, `TESTKIT_FAKE_NOW` value,
   environment variable *names* (values come from the platform, never
   from evidence), feature-flag state, and the request/flow sequence.
   If a condition was not captured, say which one and treat the replay
   as approximate until it is.
2. **Confirm 3/3.** Run the harness three times against the failing
   commit. Three failures: deterministic bug, proceed. Mixed results:
   it is a flake or race — go to step 4, do not average it away.
3. **Differential verification.** Run the same harness against the
   fixed commit. The proof pair is: fails before, passes after, same
   harness, same conditions. Capture before/after state snapshots
   (and screenshots for UI flows) into `.testkit/evidence/`.
4. **Flake analysis.** For intermittent failures, vary one dimension
   at a time: simulated clock offsets, event-loop delay, concurrency
   level, data volume, cold vs warm cache. Classify honestly:
   - *Timing race* — order-dependent; the fix is synchronization or
     idempotency, and the scenario must include the hostile ordering.
   - *Resource flake* — passes small, fails at volume; it is a real
     capacity bug wearing a flake costume. Ramp until it is
     deterministic.
   - *External dependency* — third-party latency/failure; the
     invariant must state the app's behavior when the dependency is
     down, and the scenario must simulate that, not hope for it.
   A flake is never closed as "could not reproduce" without this
   classification recorded.
5. **Promote to permanent scenario.** Every replayed incident becomes
   a scenario in `.testkit/scenarios/` bound to its invariant, so the
   gate catches regression forever. Name it for the incident, keep
   the original evidence linked.
6. **Stamp the resolution.** The closing receipt references the
   failing receipt, the harness, and the before/after pair.
   `testkit receipt verify` must pass on all of them; receipts are
   tamper-evident (SHA-256 integrity hash), and a hand-edited receipt
   blocks the gate rather than passing it.

## Rules

- Never "fix" a replay by loosening its assertions. If the harness is
  wrong, prove that separately and get the invariant change approved
  by a human (see `verify` integrity rules).
- Replay data is synthetic or redacted. Production personal data never
  enters a harness, a scenario, or evidence.
- If replay is impossible (evidence too thin), that is a finding
  about observability: add the missing capture to the `operate` loop
  before closing anything.
