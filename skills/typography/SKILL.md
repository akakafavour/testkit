---
name: typography
description: >-
  Choose and set type using measured 2026 data: single-family craft, variable fonts, headline parameters, mono as third font, serif comeback, AI typography flaws, and iOS Dynamic Type. Use for any font, scale, pairing, or setting decision. Triggers: font, typography, type scale, line-height, pairing, readability, "what font", tracking, optical size, variable font, "expressive type", "type as image".
---

# Typography

## Rule zero
Type is not support — it is the design. In 2026 the type itself carries the style.

## The real data (2,190 designer-favored sites)
- **60% of sites use one font family.** "Font pairing" is largely dead: 871
  paired sites produced 811 different pairings.
- **Inter is the exception, not the default:** under 15% of all pairings
  (~24% on Framer, ~10% on Webflow). Do not default to it.
- **Most used families:** Inter (text <15%), PP Neue Montreal (3.9%),
  Geist (3.5%), Neue Haas Grotesk (3.0%), Suisse Int'l (2.1%), ABC Diatype
  (2.0%), Aeonik (1.3%), Helvetica Now (1.0%).
- **Headline serifs:** Instrument Serif, Season Mix, GT Alpina, PP Editorial
  New, Fraunces, Feature — almost all high-contrast display serifs.
- **Monospace:** Geist Mono, IBM Plex Mono, JetBrains Mono, DM Mono,
  Roboto Mono, Space Mono. 23% of sites use mono for non-code small text
  (navigation, labels, dates, prices).
- **Paid vs free:** 67% of headline fonts are paid/custom; 56% of body fonts.
- **System fonts:** 4% of sites use device fonts; 7% of designer sites load no
  font files at all.

## Headline parameters (measured)
- **Weight:** 42% use 400; only 17% use bold or heavier. At 4× body size,
  weight is no longer what makes it a headline.
- **Kerning:** 58% tighter than default, usually 1–3%.
- **Line-height:** median **1.0** for display.
- Use `clamp()` for fluid size; `font-optical-sizing: auto` for optical size.

## The hierarchy of a type system
1. **One primary family** (variable if possible) covering weights and widths.
2. **One mono** as third font for labels, dates, prices, numbers — not for
   decoration.
3. **A second family only if the brief demands it** (e.g., editorial serif +
   UI sans). Never three competing families.

## Trend durability (choose by tier)
- **Durable (infrastructure):** variable fonts (97%+ width axis; ~60% smaller,
  ~75% fewer requests), big bold expressive type, type as the stage,
  micro-typography (optical size, `text-wrap: balance/pretty`, tight/large
  kerning), serif comeback.
- **Active (scene-dependent):** lowercase headings (warmth, Gen Z),
  dainty details (14px nav / 12px body — watch readability), maximalism,
  illogical italics (only if consistent), mono as third font.
- **Experimental (cautious):** kinetic/variable font animation (~0.3% of pages),
  eco-minimalist sans, soft-edge slab serifs, neo-grotesque for AI/SEO
  readability, retro-futuristic scripts, color fonts (~0.05% of sites).

## Font psychology (Adobe baseline)
Serif = tradition, respect, sophistication (law, finance, insurance).
Slab-serif = youthful, confident (bold but established).
Sans-serif = modern, clean (tech, startups).
Script = elegant, whimsical, romantic (headings/short phrases only).
Decorative = casual, flexible (posters, creative projects).

## Typography as the idea — where type carries the concept

Font psychology says what a typeface *feels* like. This section is about
where the letterforms themselves do the communicating. Before reaching for
an image, ask: **can the word be the visual?**

### The decision: loud or quiet
Expressive type is a budget, not a default. Spend it where the job is
identity or persuasion; keep type quiet where the job is task completion.

| Surface | Type's job | Posture |
|---|---|---|
| Agency / portfolio / campaign hero | Prove taste in 2 seconds | **Loud** — type is the visual |
| Brand launch, poster, social, packaging front | Be remembered, be recognized | **Loud** — one move, repeated |
| Editorial headline, landing hero | Carry the argument | **Medium** — expressive headline, calm body |
| Product UI, dashboard, forms, checkout | Get out of the way | **Quiet** — hierarchy only, no tricks |
| Legal, docs, error states | Be unambiguous | **Silent** — clarity is the whole job |

One loud move per surface. If the headline is doing something, everything
around it calms down. Two expressive moves compete and both read as noise.

### The moves (pick one, log why)
1. **Type as image.** The word becomes the picture: a letterform carries the
   concept (the "o" as a ball / lens / planet), stretched type = speed,
   broken type = disruption, stacked type = weight or pressure, outlined
   type = absence or draft state. The manipulation must *mean* the word —
   if the same treatment works on any other headline, it is decoration.
2. **Type × photography.** Overlap the subject (in front / behind / both),
   mask type with the image or the image with type, use type as a window.
   Rules: keep a legible core (the first read must survive), protect faces
   and eyes from letterform collisions, and check contrast at every point
   the type crosses the image — not just on average.
3. **Type × layout.** Break the grid on purpose: bleed off an edge, rotate
   90°, run vertically, set type as texture/background at low contrast,
   let one word span columns the rest of the layout respects. A break only
   reads as intentional if the grid it breaks is visible everywhere else.
4. **Type × motion.** Words that assemble, distort on scroll, respond to
   cursor, or shift weight/width via variable axes. Motion must reveal or
   emphasize meaning (a word becoming bolder as you scroll = conviction),
   never just move because it can. Gate behind `prefers-reduced-motion`;
   the static frame must still read as a finished design.
5. **Type × system.** The expressive move becomes a repeatable brand device:
   same treatment on hero, section headers, social, packaging. A one-off
   trick is a poster; a repeated rule is an identity. Log it in `DESIGN.md`
   with the named style from `style-panorama`.

### Interaction rules
- **Legibility floor:** expressive never means unreadable. The primary word
  reads at a glance, at thumbnail size, in grayscale. Test all three.
- **Contrast is measured where type sits**, including over images and
  textures. If it fails, scrim, shift, or simplify — do not hope.
- **Real text stays real.** Expressive type is still selectable, indexable
  text (or has an accessible name), never baked into an image. Screen
  readers get the word, not the artwork.
- **Responsive behavior is designed, not discovered.** Decide what the move
  does at 360px: scale, stack, or simplify to the quiet version. A hero
  that only works at desktop width is unfinished.
- **Neighbors stay quiet.** When type is loud, imagery, color, and motion
  step back. When imagery is loud, type returns to hierarchy duty.

### Failure modes
- Expressive treatment that would fit any headline (decoration, not idea).
- Two loud moves on one surface; loud type on a task surface (checkout,
  settings, errors).
- Type over a busy photo with average-case contrast and unreadable pockets.
- Kinetic type with no reduced-motion fallback or no finished static frame.
- The move exists only in the hero and nowhere else in the brand system.

### Check before finishing
1. Can I say in one sentence what the type treatment *means*?
2. Is there exactly one loud move, and is everything else quieter?
3. Does the primary word survive thumbnail, grayscale, and 360px?
4. Is the text real text with measured contrast where it sits?

## AI typography flaws — do not do these
- Inter as the default font stack.
- Geist/Geist Mono outside Vercel-style projects.
- The trend triad: Space Grotesk headline + Instrument Serif italic accent +
  Inter/Geist body.
- Isolated italic serif word ("build *beautiful* products") unless systematized.
- Playfair / Instrument / DM Serif Display used as the "premium" shortcut.
- `font-semibold` (600) as the heaviest weight on the page.
- `text-6xl` / `text-7xl` + `tracking-tight` on every heading.
- Negative tracking on 14–16px body or labels.
- Gradient-clipped headline text.
- `text-wrap: balance` on every header.
- All-caps eyebrow above every block.
- Monospace for non-code chrome.
- Fake italics; missing optical size.
- Non-tabular numbers on stats, pricing, or tables
  (use `font-variant-numeric: tabular-nums`).

## iOS / Apple constraint (hard)
Custom fonts must support Dynamic Type. If the user increases system text size
and the label truncates instead of wrapping, it is an accessibility violation.
System fonts: SF Pro, SF Compact, SF Mono, New York; SF Symbols 7,000+.

## Variable font fallback
Use variable fonts where possible; know `font-variation-settings` and the
W3C `tech()` tokens for VARC, beyond-64k glyphs, and cubic `glyf` as future
capabilities. Do not rely on them for production yet without a fallback.

## Failure modes
- Two similar sans families competing.
- Display serif used for body.
- Everything bold.
- Headline and body size too close — hierarchy collapses.
- Lines running 120+ characters.

## Variable fonts as infrastructure (not a "look")
- One file across weight/width/optical axes. ~82KB variable file replaces
  4 × ~53KB statics (~60% smaller, ~75% fewer requests, 0.5–2s faster mobile).
- Support 97%+ — adopt as default.

### @font-face range syntax
```css
@font-face {
  font-family: "Inter var";
  src: url("/fonts/inter.woff2") format("woff2-variations");
  font-weight: 100 900;
  font-display: swap;
}
```

### Animating axes
```css
.cta:hover {
  font-variation-settings: "wght" 650;
  transition: font-variation-settings 160ms ease;
}
```
- **Never animate `font-size` in scroll-driven animations** — it forces
  main-thread work. Use `font-variation-settings` instead.
- **`@property` unlocks GPU interpolation:** declare `syntax: "<number>";
  inherits: false; initial-value: 0;` so the browser can interpolate custom
  properties without layout. Without `@property`, custom property transitions
  fall back to main-thread discrete interpolation.

### Micro-typography craft
- `font-optical-sizing: auto` for optical sizing.
- Variable-weight transitions on hover/scroll.
- Kinetic text: GSAP SplitText auto-adds `aria-label`/`aria-hidden`.
- **Tighten tracking on large display, loosen on small.**
- `text-wrap: balance` (Chrome 114+, Firefox 121+, Safari 17.4+) — equalizes
  heading line lengths.
- `text-wrap: pretty` (Chrome 117+) — prevents single-word last lines.

### Font selection by scenario
| Scenario | Recommended variable font | Why |
|---|---|---|
| Dashboards / SaaS | Inter, IBM Plex Sans | Inter designed for screens; IBM Plex reliable in dense layouts |
| Creative interfaces | Space Grotesk, Manrope | Clear typographic voice for headings; Manrope friendly |
| Advanced design systems | Roboto Flex | Variable from day one, wide axes, precise weight/width/optical control |
| Content-heavy | Source Sans 3 | Calm, balanced, readable over long sessions |

### Durability verdict
- **Durable (infra):** variable fonts, micro-typography.
- **Accent layer only:** maximalism / oversized type.
- **Fad-ish (watch readability):** lowercase headings, dainty details
  (14px nav / 12px body), illogical italics.

## Data note
Percentages here come from an aggregated survey of ~2,190 designer-favored sites reported in a 2026 web-typography roundup. The original source was not included in the brief. Treat the numbers as **directional** (Inter is overrepresented on Framer-style sites; single-family is common; high-contrast display serifs dominate headline picks) — not as a citable statistic for client decks.

## Boundary with illustration and immersive-media
For custom illustrated letterforms (drawn letters as a brand device), load
`illustration`. For web/app masking, video, parallax, or 3D that involves type,
load `immersive-media`. This skill owns the type decision; those skills own the
technique, fallback, and performance.
