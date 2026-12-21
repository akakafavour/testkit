---
description: Adversarial fresh-context review of the current diff
argument-hint: [base branch or PR]
---

Review this change with TestKit. $ARGUMENTS

1. Load the `review` skill. Review cold from the diff; do not read the
   author's summary first, and do not review your own work in the same
   context that wrote it.
2. Hunt by failure class on two axes: spec/invariants and production
   standards. Try to disprove every finding before reporting it.
3. Convert survivors into triage briefs, and into scenarios where
   possible. Confirmed P0/HIGH findings block the gate.
4. Verdict plainly: approve, approve with advisories, or block — with
   coverage stated (what was checked, what was not).
