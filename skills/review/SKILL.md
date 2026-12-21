---
name: review
description: >-
  Adversarial fresh-context review of a diff before merge. Use when the user
  says "review this", "check my code", "is this PR safe", before merging any
  agent-written change, or when `verify` passes but the change is large,
  risky, or touches money, auth, or data.
license: MIT
allowed-tools: Bash Read Grep
---

# Review Skill (Adversarial Diff Review)

Passing scenarios prove declared invariants hold. Review hunts what was
never declared: the production bug hiding in a diff that tests green.
The reviewer is never the author — a fresh context (different agent,
subagent, or at minimum a new session with no memory of writing the
code) reads the change cold, the way production will.

## The two axes

1. **Spec axis — does it do what was decided?** Check the diff against
   `.testkit/brain/decisions.md`, `architecture.md` invariants, and the
   task brief. Wrong behavior, missing behavior, behavior nobody asked
   for, and invariant-adjacent changes with no scenario update all
   belong here.
2. **Standards axis — will it survive production?** Error handling on
   every external call, auth/tenancy checks on every new surface,
   input validation, idempotency on retries and webhooks, transaction
   boundaries, unbounded queries/lists, N+1 patterns, secrets in code
   or logs, migration safety under the running version, and what
   happens at 10x data or when a dependency is down.

## Procedure

1. **Read the diff cold.** Start from `git diff` against the base
   commit, then read the surrounding code the diff touches. Do not read
   the author's summary first; summaries anchor reviewers.
2. **Hunt by failure class**, not line by line: money, identity,
   tenancy, data loss, concurrency, time, external failure, resource
   exhaustion. For each class, name the surfaces in this diff that
   could violate it, or state the class does not apply.
3. **Try to disprove every finding.** Before reporting, attempt to kill
   it: find the guard, the test, the invariant, the framework behavior
   that makes it safe. A finding that survives a genuine disproof
   attempt is confirmed; one that cannot be settled from code becomes
   a scenario to run, not an opinion to argue about.
4. **Convert survivors into evidence.** Each confirmed finding gets a
   triage brief (mechanism, blast radius, reproduction). Where
   possible, author the scenario that proves it — a failing receipt
   ends debates that review comments cannot.
5. **Verdict, plainly:** approve, approve with advisories, or block.
   Confirmed P0/HIGH findings block the gate exactly like failed
   receipts, until a scenario proves the fix on the new commit.

## Rules

- Review the change that exists, not the one described. If the diff
  does more than the brief, the extra is reviewed hardest.
- No style wars. Formatting and naming preferences are advisories at
  most; only measured or invariant-linked findings block.
- A clean review states what was checked and what was not (files
  skimmed, classes not applicable, surfaces needing runtime proof).
  "LGTM" with no coverage statement is not a review.
- The author fixes; the reviewer re-reviews the fix diff. Self-approval
  after fixes voids the fresh-context rule.
