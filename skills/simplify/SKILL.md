---
name: simplify
description: >-
  Minimal-code discipline during implementation and measured tech-debt
  audits. Use when the user says "keep it simple", "this is getting bloated",
  "refactor", "tech debt", "do we need this dependency", or when a diff adds
  far more code than the feature seems to require.
license: MIT
allowed-tools: Bash Read Grep
---

# Simplify Skill (Less Code, Proven Necessary)

Agent-written code bloats by default: new abstractions for one caller,
dependencies for ten lines of logic, configuration for values that
never change. Every line is a future bug surface and a future reader's
tax. This skill applies minimal-code discipline while building and
audits debt with measurements afterward — advisory unless measured,
per the gate rule.

## During implementation (the laziness ladder)

Before writing code, climb down, in order:

1. Does this need to exist at all? (Check `decisions.md` non-goals.)
2. Does the codebase already do it? Search before writing; reuse beats
   rewrite, and a second implementation of the same rule will drift.
3. Does the platform/framework do it natively? Prefer the boring
   built-in over a new dependency.
4. Can it be a small, direct implementation instead of a general
   framework? Generality is bought only with a second real caller.
5. Only then: write the smallest thing that satisfies the invariants,
   with scenarios proving it.

Never simplified away, at any rung: input validation, auth/tenancy
checks, error handling on external calls, accessibility basics, and
the scenarios that prove the invariants. Simplicity that cuts safety
is not simplicity; it is deferred incident.

## Debt audit (periodic, measured)

Run on a cadence (monthly, or before major features) and record
findings with numbers:

- **Dead code**: unreachable branches, unused exports/files, feature
  flags whose rollout finished. Measure lines/files; deletion is the
  fix, verified by the full scenario set staying green.
- **Duplication**: the same rule implemented in multiple places —
  especially money, permission, and validation rules, where drift is
  a correctness bug, not a style issue.
- **Dependency weight**: each dependency's size, maintenance status,
  CVE exposure, and what fraction of it is actually used. A dependency
  used for one function is a deletion candidate with a receipt.
- **Complexity hotspots**: files/functions where change frequency ×
  defect history (from receipts and lessons) concentrates. Refactor
  proposals cite that history, not aesthetics.
- **Configuration sprawl**: env vars and flags nobody can explain;
  each survivor gets an owner and a reason in `decisions.md`.

## Rules

- Refactors are behavior-preserving and scenario-proven: gate green
  before, gate green after, same commit discipline. A refactor that
  changes behavior is a feature and gets interviewed as one.
- Debt findings block only when measured against a declared budget
  (bundle size, build time, error concentration) or when they hide a
  correctness risk. Otherwise they are ranked advisories with owners.
- Deleting code is a deliverable. Report lines and dependencies
  removed with the same pride as features shipped.
