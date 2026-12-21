---
name: anti-ai-tells
description: >-
  Detect and remove AI design defaults. Use on every design before delivery. Forces reasons for every choice. Triggers: "looks AI", "generic", "make it original", "not Inter", "not purple", design QA, slop.
---

# Anti-AI-Tells

## The principle
A tell is a choice made by default, without a reason. It is not that the choice
is bad — it is that it was not decided. Every element must have a **reason
sentence**: "This is here because ______."

## Banned defaults (replace with a decided choice)
- Indigo/violet/purple gradient as the primary identity.
- Inter / Roboto / Open Sans as the only typeface, used for display and body.
- Emoji as icons or bullets.
- Eyebrow / kicker: tiny tracked uppercase label above every heading.
- Pill badge above the hero headline.
- One word of the headline in italic serif, color, or underline.
- Three identical feature cards with icons in rounded squares.
- One medium border radius (12–16px) on everything.
- Soft grey shadow under every card.
- Monospace micro-labels used as "technical" decoration.
- Index numbering (01 / 02 / 03) as structure.
- Hairline dividers and 1px outlined boxes.
- Decorative pulsing status dot.
- Fade-and-rise on every section.
- Stock section order: hero → logos → features → testimonial → pricing → CTA.
- Performative labels: "Field notes", "Quietly trusted by", "On our desks".
- "Supercharge", "seamlessly", "build the future of".

## The replacement procedure
Do not swap one tell for another known "clean" default — that becomes the next
tell. Instead:
1. **Draw from the subject.** The palette, type, and structure should come from
   the product's world, not from a design trend.
2. **Derive from the brief.** If the brand is a bakery, the type and texture
   should come from baking, not from "modern SaaS".
3. **Choose one signature move** — one distinctive decision per page, and
   repeat it deliberately.
4. **Vary the section composition.** Do not use the same layout family for
   every section.

## The reason log
For every major choice, output one line:
`Choice → because → what it replaces.`
If you cannot fill "because", the choice is a default. Change it.

## Check
1. Could this page belong to any product in any industry? If yes, fail.
2. Is there one decision a competitor would not have made? If no, fail.
3. Are there more than two "clean" defaults from the banned list still present?

## Named-direction rule (style-panorama upgrade)
Banning defaults is not enough. Choose a named style from `style-panorama`
(one of the 15 categories, or a deliberate combination of two) and log the
reason it fits the brief, plus one explicit rejection. "Clean, modern,
premium" is not a direction.

## Typography tells (from measured AI-tell registry)
- Inter default; Geist outside Vercel; the Space Grotesk / Instrument Serif /
  Inter triad; isolated italic serif word; Playfair as premium; 600 as heaviest;
  text-6xl + tracking-tight on every heading; negative tracking on body;
  gradient-clipped text; text-wrap: balance on every heading; uppercase eyebrow;
  mono chrome; fake italics; non-tabular numbers.
