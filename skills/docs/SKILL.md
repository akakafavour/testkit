---
name: docs
description: >-
  Documentation that is proven, not promised — README/quickstart executed,
  ADRs captured, changelog from the receipt trail. Use when the user says
  "write docs", "README", "changelog", "release notes", "document this
  decision", or before open-sourcing or onboarding users/teammates.
license: MIT
allowed-tools: Bash Read Grep
---

# Docs Skill (Docs That Are Tested)

Documentation lies by drift: the quickstart that stopped working three
releases ago, the changelog claiming features receipts never proved,
the decision nobody wrote down being re-litigated monthly. This skill
treats docs as claims and verifies the verifiable ones.

## Prove the executable docs

1. **Quickstart/README commands run.** Extract documented install and
   first-run commands and execute them in a clean sandbox or local
   scratch copy, exactly as written, in order. Every command exits as
   documented and produces the documented result, or the doc is fixed
   (or the code is — triage decides which is wrong). This is a
   `process` scenario; it re-runs on every release.
2. **Examples and snippets compile/run** against the current version.
   API examples are checked against the real API surface from
   `testkit map`; renamed endpoints and parameters fail the docs check.
3. **Version and requirement claims match reality**: runtime versions,
   platform support, pricing/plan limits, feature availability
   (built vs in-build vs roadmap — labeled as such, never blurred).
4. **Links and references resolve**: internal links, anchors, file
   paths, and command names mentioned in docs exist.

## Capture decisions and changes

- **ADRs** for expensive-to-reverse decisions, written at decision
  time (see `interview`): context, options, choice, consequences,
  revisit trigger. Stored in `.testkit/brain/adr/` or the repo's docs,
  linked from `decisions.md`.
- **Changelog from receipts.** Release notes are generated from the
  receipt trail and merged changes: what was proven, on which commit,
  with known limits stated. A feature with no passing scenario is
  described as such or left out — marketing copy never upgrades a
  `NOT_PROVEN` into a claim.
- **Runbooks** for operations the `operate` loop performs (deploy,
  rollback, rotate secrets, restore backup) live where the on-call
  human or agent will actually find them, and are rehearsed, not just
  written (see `resilience`).

## Audience honesty

- Docs state who they are for (evaluator, user, contributor, operator)
  and do not mix audiences in one page without signposting.
- Known limits are documented with the same prominence as features.
  A limits section is a trust feature; its absence is a finding.
- Screenshots and demos are regenerated when UI changes, or removed.
  Stale visuals are unfulfilled promises with pictures.

## Rules

- Docs changes ship with the code change they describe, in the same
  commit where practical; a follow-up docs ticket is a drift
  appointment.
- The docs check is part of the gate for releases: broken quickstart
  blocks a tagged release the way a failed scenario blocks a deploy.
