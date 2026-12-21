---
name: web-quality
description: >-
  Accessibility, performance budgets, SEO basics, and design-slop checks as
  invariants. Use when the user says "make it accessible", "site is slow",
  "SEO", "Core Web Vitals", "looks AI-generated", or before a public launch
  of any web surface.
license: MIT
allowed-tools: Bash Read Grep
---

# Web-Quality Skill (Budgets as Invariants)

Quality that is not measured regresses silently. This skill declares
web-quality budgets as invariants — accessibility, performance,
discoverability, and design integrity — and proves them with
deterministic checks the host agent runs through its browser and tools,
receipted like any other scenario. Budgets are set per product in
`architecture.md`; the defaults below are starting points to approve,
not laws.

## Accessibility (WCAG-minded, executable)

- Automated checks (axe-class tooling via the host browser) on every
  core screen: zero critical violations to ship; serious violations
  triaged with owners.
- Keyboard-only completion of core flows (signup, checkout, primary
  task): visible focus, logical order, no traps.
- Contrast ratios, target sizes, labels on every input and icon
  button, alt text policy for meaningful images, reduced-motion
  respected.
- Screen-reader smoke pass on the primary flow where tooling allows;
  where it does not, the gap is named `NOT_PROVEN`, not assumed fine.

## Performance budgets

- Core Web Vitals thresholds declared per template (e.g. LCP, INP, CLS
  budgets on mid-tier mobile), measured in the sandbox/browser with
  throttling, not on the developer's fast machine.
- Bundle and asset budgets: JS/CSS weight per route, image weight and
  formats, font loading strategy. A budget breach in CI is a failed
  receipt, argued with numbers or not at all.
- API latency budgets join the same ledger (p95 per core endpoint),
  so frontend and backend performance regress in one place.

## Discoverability (SEO basics, proven not promised)

- Title/meta/canonical present and unique per indexable route;
  sitemap generated and valid; robots rules match intent (staging
  never indexable, production never accidentally blocked).
- Structured data where the product type warrants it; Open Graph /
  social cards render correctly (checked, not assumed).
- Crawlable content: core pages render meaningful HTML without
  depending on client JS the crawler may not run.

## Design-integrity checks (deterministic slop detection)

- Rules that run without a model: placeholder text shipped, lorem
  ipsum, dead links, broken images, inconsistent spacing scale,
  off-palette colors, multiple competing primary buttons, empty
  states missing on list screens, error states missing on forms.
- Each rule is a check with a verdict; taste remains human, but the
  mechanical tells of unfinished work are gateable at LOW/MEDIUM.

## Rules

- Budgets are invariants: changing one is a human decision recorded in
  `architecture.md`, never a quiet edit to make CI green.
- Measure on representative devices/networks; a budget proven only on
  flagship hardware is `NOT_PROVEN` for the users who matter.
- Accessibility findings on core flows are HIGH. Excluding users is a
  functional regression, not a polish item.
