---
name: localization
description: >-
  Design and write for multiple languages: text expansion, RTL, dates, currency, tone. Use when a product or page ships in more than one language. Triggers: localization, translation, RTL, Arabic, Hebrew, text expansion, multilingual, i18n, "will this fit in German".
---

# Localization

## Text expansion — design for the worst case
English is unusually compact. Typical expansion:
- **German, Dutch:** ~+50% or more
- **French, Italian:** ~+30%
- **Russian:** ~+40%
- **Arabic (RTL):** ~+25%
- **Japanese / CJK:** often contracts

Size containers for the worst case, allow wrapping, or truncate with
grapheme-aware logic. A 96px English button will overflow in German.

## RTL is a layout direction, not a text setting
- Mirror navigation, alignment, and directional icons (back arrows, progress).
- Use CSS logical properties (`margin-inline-start`, not `margin-left`).
- Do not mirror logos, charts, or media controls blindly.
- Numbers and Latin text stay LTR inside RTL text — test mixed-direction strings.
- Figma and most frameworks do **not** auto-mirror; the RTL variant is a
  deliberate design decision.

## Writing rules
- Never concatenate strings — word order differs by language.
- Dates, currency, units, and names follow locale rules.
- Leave room for longer labels; never fix a label to a pixel width.
- Tone does not translate literally — review the voice in each language.

## Test
Pseudo-localization before real translation: expand strings 30–40%, add
accents, and check truncation.

## Output
A localization checklist + screenshots of the worst-case language per screen.

## Failure modes
- Designing only in English and "translating later".
- Hardcoded left/right.
- Truncating with character count instead of grapheme count.
