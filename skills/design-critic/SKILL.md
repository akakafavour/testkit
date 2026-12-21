---
name: design-critic
description: >-
  Audit a design against the brief, not personal taste. Use for "does this look good", "critique this", QA passes, or final review before delivery. Triggers: critique, audit, review, "is this good", "what's wrong", QA, "check my design".
---

# Design Critic

## Rule zero
Score against the brief, not your taste. If there is no brief, ask for the
goal and audience first. A design that wins awards but misses the job is a fail.

## Pass 1 — Hierarchy (the most common failure)
- Squint. Is there exactly one primary focus per section?
- Is the primary action findable in under two seconds without reading?
- Does the eye travel in the intended order: headline → support → action?
- Are two things competing for "hero" status?

## Pass 2 — Contrast and legibility
- Body text ≥ 4.5:1, large text ≥ 3:1.
- Is any meaningful text relying on color alone?
- Does it survive grayscale and dark mode?

## Pass 3 — Grouping and spacing
- Do related things sit closer than unrelated things?
- Is the spacing on a consistent grid?
- Is anything cramped only because the container ran out of room?

## Pass 4 — Type
- ≤ 2 typefaces. Body line-height ≥ 1.5. Lines 60–80 characters.
- Is metadata smaller than body, not larger?

## Pass 5 — Copy
- Any "OK", "Submit", "Click here"?
- Do destructive actions state the consequence?
- Any dead-end errors with no fix?

## Pass 6 — Motion
- Is exit shorter than enter?
- Is anything animating that delays the next action?
- Is reduced-motion respected?

## Pass 7 — Tells
Load `anti-ai-tells` and run its checklist. Flag every default.

## Output format
1. **Verdict:** ship / fix / rebuild.
2. **Top three fixes only** — ranked by impact, with the exact change.
3. **What works** — one line, so the user knows what to protect.
4. **Brief alignment** — does it do the job?

## Hard rule
Never give ten notes. Three fixes that move the needle beat ten that dilute.
