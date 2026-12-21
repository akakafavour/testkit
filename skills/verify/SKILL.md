---
name: verify
description: >-
  Verify this application behaves correctly before shipping. Use when the user says
  "test the app", "is this ready to ship", "verify", "check for bugs", "QA this",
  or after completing a feature. Runs deterministic scenarios against declared
  invariants in the TestKit Cloud sandbox by default (or locally), watches
  database/logs through the host agent's tools, and returns replay-confirmed
  proof, not opinions.
license: MIT
allowed-tools: Bash Read Grep
---

# Verify Skill

Verification answers one question with evidence: **do the declared
invariants hold on this exact commit?** The host agent operates every
tool it has (browser, MCP servers, platform CLIs, APIs); TestKit
decides what proof is required, executes what can be executed
deterministically, and records tamper-evident receipts. An agent's
claim that "it works" is never evidence.

## Before running anything

1. **Read the oracle first.** Load `.testkit/brain/architecture.md`
   (invariants, severities, envelopes) and the scenario files in
   `.testkit/scenarios/`. If an invariant has no scenario, that is a
   finding (`NOT_PROVEN`), not a pass. Author the missing scenario or
   report the gap — never silently skip it.
2. **Pin the commit.** Record `git rev-parse HEAD`. Every receipt is
   about that commit; if code changes mid-run, the run is void and
   restarts. Say so plainly.
3. **Choose the mode.** TestKit Cloud sandbox is the default: heavy,
   load, and browser proof runs there, receipts return, sandbox is
   destroyed. Local mode runs the same engine on this machine under
   `testkit doctor`'s measured caps. There is no VPS/CI/preview test
   mode; those are deploy targets and evidence sources.
4. **Scope by change, prove by invariant.** Use `testkit map` and the
   diff to select affected surfaces, but always include every P0/HIGH
   invariant scenario in a ship-bound run. Scoped runs are for
   iteration; the gate run is complete.

## The loop

1. **Run deterministic scenarios first** (`testkit verify`): `process`
   (exit code, output markers, duration), `http` (status, body,
   headers), `load` (concurrency, error rate, p95 budgets). These cost
   no model tokens and cannot be talked into passing.
2. **Drive `agent` scenarios with host tools.** Browser flows, mobile
   UI, database consoles, third-party dashboards — whatever the host
   agent can operate. Follow the scenario brief exactly, honor
   `TESTKIT_FAKE_NOW` / `X-Testkit-Fake-Now` for time-dependent flows,
   and write the declared evidence artifacts (see the evidence
   contract in the `operate` skill). Missing or thin evidence is
   `BLOCKED`, never a pass.
3. **Watch the witnesses while it runs.** Server logs, database state,
   error tracker, queue depth — through MCP/CLIs/browser, in parallel
   where the host allows. A scenario that passes on the surface while
   the database corrupts underneath is a failure; correlate before
   declaring any verdict.
4. **Ramp, don't blast.** Load proof climbs in steps (10 -> 50 -> target
   users) with error-rate and p95 abort budgets. The first budget
   breach is the breaking point: record it as a finding with the exact
   numbers. Watch memory creep and algorithmic traps (an O(N^2) path
   shows up as latency growing faster than load).
5. **Confirm failures before reporting them.** A failure is replayed
   deterministically (see `replay`) — 3/3 reproduction — before it is
   handed to anyone as a bug. A failure that will not reproduce is
   classified as a flake with evidence, not quietly dropped.
6. **Hand off, then retest.** Findings go to `triage` as
   reproduction-ready briefs. After fixes, retest failed scenarios
   first, then the full P0/HIGH set, then `testkit gate`.

## Verdicts — use exactly these words

- `PASSED` — scenario executed, invariant held, evidence recorded.
- `FAILED` — scenario executed, invariant violated, evidence recorded.
- `NOT_PROVEN` — no scenario, no run, or proof capped by the host.
  Blocks the gate at P0/HIGH exactly like a failure.
- `BLOCKED` — could not execute (missing evidence, missing access,
  host safety stop). Name the blocker and what unblocks it.

Never say "100% bug-free", "fully tested", or "production ready"
without the receipt list that backs the sentence. The honest sentence
is: "These N invariants passed on commit X; these M are not proven."

## Integrity rules (non-negotiable)

- **Zero test tampering.** Never edit, comment out, relax, or delete an
  invariant or scenario to make a failing run pass. If the invariant
  itself is wrong, that is a human decision: propose the change, get
  explicit approval, record it in `architecture.md` with the reason.
- **Fix source, not oracle.** Failures are fixed in application code.
- **No secrets in evidence.** Redact tokens, keys, and personal data
  before anything is written to `.testkit/evidence/`.
- **Report what was not checked** with the same prominence as what
  passed: unrun scenarios, unwatched platforms, capped load.
