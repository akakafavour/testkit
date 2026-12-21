---
name: ship-gate
description: >-
  Block commits, pull requests, merges, publishes, and production deployment
  when invariants are unproven or P0/HIGH findings are open. Use before any
  ship action, when the user asks "can we ship", or when a hook stops a
  command and the user asks why.
license: MIT
allowed-tools: Bash Read
---

# Ship-Gate Skill

The gate is where proof becomes consequence. Everything else in
TestKit produces evidence; the gate is the one place evidence can
say **no** — to a commit, a merge, a publish, a deploy — and make it
stick through hooks, not advice.

Core distinction:

- **Advice + a measurement = a gate.** A measured invariant violation
  blocks.
- **Advice without a measurement = advisory.** Opinions, style,
  "best practice" — recorded, never blocking.

## Decision table

`testkit gate` evaluates the receipt ledger for the current commit:

| Ledger state | Verdict |
|---|---|
| Empty — no scenarios, no receipts | **BLOCK.** No receipt means not proven. |
| Any P0/HIGH receipt `FAILED` | **BLOCK.** |
| Any P0/HIGH receipt `NOT_PROVEN` (unrun, capped, missing scenario) | **BLOCK.** Unproven is not passed. |
| Any receipt failing integrity verification (tampered) | **BLOCK.** |
| Only MEDIUM/LOW findings open | Pass with advisories listed. |
| All declared invariants `PASSED` on this commit | **PASS.** Release receipt stamped. |

Receipts from an older commit do not prove the current one. If code
changed after the run, the gate treats P0/HIGH invariants as
`NOT_PROVEN` until re-verified.

**Supersession:** receipts are never edited or deleted. When every
invariant a blocking receipt failed has since passed in a later,
integrity-valid receipt, the old failure is superseded and no longer
blocks — the ledger keeps the history, the gate reads the latest
verdict per invariant. A partial re-pass still blocks on the
invariants not yet re-proven, and a tampered receipt is never
superseded.

## How enforcement works

- `testkit hook pre-tool-use` intercepts ship commands only (git
  commit/push/merge, PR create/merge, publish, deploy commands) in
  TestKit-governed projects, and blocks that one tool call (exit 2)
  when the gate blocks. Ordinary commands — including every command
  needed to fix the failure — always run. Ungoverned repositories
  are never touched.
- `testkit hook pre-commit` enforces the same verdict for humans and
  agents outside a hooked host.
- `testkit hook stop` warns at session end when the ledger would
  block, so nobody discovers it at deploy time.
- CI runs `testkit gate` on the exact commit as a required check;
  a green local gate with a red CI gate means the environments
  differ, and that difference is itself a finding.

## Overrides — possible, never silent

A human may override a blocked gate only by a written, scoped,
dated acceptance: which invariant, which commit, what risk, when it
expires. The override is recorded alongside the receipts; it never
edits a receipt, never turns `FAILED` into `PASSED`, and the next
commit starts blocked again until proven. An agent may never
override, and may never ask leading questions to manufacture one.

## Answering "can we ship?"

Answer from the ledger, in this shape: gate verdict, commit,
invariants passed/total by severity, what is blocking (invariant,
evidence path, owner), what was not checked, and the single next
action that unblocks. If the gate has not been run on this commit,
the answer is "not proven yet" plus the command to run — never a
guess dressed as confidence.
