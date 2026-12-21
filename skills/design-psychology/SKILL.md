---
name: design-psychology
description: >-
  Apply cognitive laws to interface decisions. Use when users face too many choices, targets are hard to hit, or grouping feels wrong. Triggers: cognitive load, Hick's law, Fitts's law, Gestalt, "too many options", decision fatigue.
---

# Design Psychology

Use these as diagnostic questions, not decoration.

## Hick's Law — choice takes time
Decision time grows with the number of equivalent options. Cap any single
decision screen to **3–5 visible primary options**. If you need more, group,
default, or progressively disclose.

## Fitts's Law — targets must be reachable
Time to acquire a target depends on distance and size. Bigger and closer is
faster. Touch targets **≥ 44 × 44 px**, with **≥ 8 px** spacing between
adjacent targets. Do not place destructive actions next to frequent ones.

## Gestalt — grouping is automatic
Users group by proximity, similarity, closure, and common fate. If the grouping
the user sees is not the grouping you intended, fix the proximity or the
container — not the label.

## Miller's Law — working memory is limited
Chunk information. Five to seven chunks is a comfortable range for a decision;
more than that needs structure.

## Jakob's Law — familiarity wins
Users expect your product to work like the products they already use. Break
convention only when the break saves meaningful effort.

## Check
1. How many equivalent choices are on this screen?
2. Can the primary target be hit comfortably on a phone?
3. Does the visual grouping match the task grouping?

## Boundary with persuasion-psychology
This skill covers cognitive law for interface decisions (Hick, Fitts, Gestalt,
Miller, Jakob). Persuasion, behavior change, habit loops, social proof, scarcity,
and dark-pattern ethics live in `persuasion-psychology`.
