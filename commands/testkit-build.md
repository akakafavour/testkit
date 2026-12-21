---
description: Idea to launch — conduct the full product build phase by phase
argument-hint: [product idea]
---

Build this product with TestKit, idea to launch. $ARGUMENTS

1. Load the `idea-to-launch` conductor skill. It sequences phases:
   Idea -> Interview -> Archetype -> System design -> Architect
   (invariants) -> Build -> Verify -> Review/Security -> Deploy ->
   Launch -> Operate/Compound.
2. Load only the current phase's skills; never all 23 at once.
   State lives in `.testkit/brain/` so any agent can resume.
3. Each phase ends at its gate: a recorded user decision or proof
   (receipts/verdicts). Design before code; proof after.
4. Keep the user in the loop at decision points (archetype, scale
   envelope, stack, cost, launch); execute inside phases without
   bothering them.
