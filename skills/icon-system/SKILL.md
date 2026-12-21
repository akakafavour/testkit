---
name: icon-system
description: >-
  Choose and apply icon systems with consistent stroke, size, weight, and states, using scenario-based decision trees. Use when a project needs icons, when icons look mixed, or when choosing between libraries. Triggers: icons, icon library, Phosphor, Lucide, Tabler, Heroicons, Iconify, Material Symbols, stroke, fill, duotone.
---

# Icon System

## Hard rules
- **Prefer Lucide or Heroicons** for stroke consistency in product UI.
- **Material Symbols Variable Font** for axis-controlled responsive icons.
- **Iconify** for cross-library aggregation in dashboards.
- **Do not use icon fonts** (glyph-based) — they need extra ARIA work and have
  been superseded by SVG sprite + `<symbol>` in every modern stack.
- One primary library per project. If you need aggregation, Iconify — not two
  hand-picked libraries mixed together.

## Decision tree by scenario
| Scenario | Choice | Reason |
|---|---|---|
| React/Next.js + shadcn/ui | **Lucide** | Default for shadcn/ui; de facto modern React standard |
| Many specific icons (dashboards, admin) | **Tabler** | 6,100+ icons, outline + filled, niche concepts covered |
| Tailwind project, limited UI actions | **Heroicons** | 316 icons × 4 styles (outline/solid/mini/micro), polished at small sizes |
| Design-system-heavy product, weight variants | **Phosphor** | 6 weights (thin/light/regular/bold/fill/duotone) |
| Axis-controlled responsive icons | **Material Symbols Variable Font** | 4 axes: FILL 0–100, wght 100–700, GRAD −50 to 200, opsz 20–48 |
| Cross-library aggregation | **Iconify** | ~300k icons, 200+ sets, unified API |

## Library scale reference (2026)
Phosphor 9,072 · Glyphs 6,000+ · Tabler 5,200–6,100+ · Fluent 4,000+ ·
Atlas 2,701 · Material Icons 2,000+ · Bootstrap Icons 2,000+ ·
Iconoir 1,500+ · Boxicons 1,500+ · Heroicons 288–316 · Feather small.
Icon fonts (avoid): Font Awesome, Remix Icon, Line Awesome, Eva Icons,
Octicons, Typicons, Microns.

## Bundle and tree-shaking rules
- **Phosphor anti-pattern:** importing the same icon at two weights doubles
  bundle cost — each weight is a separate import path.
- **Tree-shaking (2026):** Lucide v0.400+ (ESM-only named exports),
  Heroicons v2 (ESM), Tabler (ESM) — per-icon tree-shaking guaranteed.
- **SVG sprite vs tree-shake:** for 50–200 icons, inline named imports produce
  comparable or smaller bundles than hand-crafted sprites. Sprites win for
  micro-frontends or SSR + hydration sharing one sprite reference.

## Style and states
- Outline for UI, fill for active/selected, duotone only if the brand calls for it.
- One stroke width across the set (e.g., 1.5 or 2px).
- Size system: 16 / 20 / 24 / 32; optical alignment on the text baseline.
- Decorative icons `aria-hidden="true"`; meaningful icons need a label or
  visible text. Never use emoji as icons unless the brand deliberately does.

## Output
One-line library decision + reason, stroke/size spec, import pattern, and
the icon list used.
