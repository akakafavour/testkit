---
name: component-library
description: >-
  Design and specify navigation menus, headers, footers, documentation sites, and common page components. Use when building a site structure or when a page is overcrowded. Triggers: navigation, nav menu, header, footer, docs site, documentation, de-clutter, overcrowded page, component list, mega menu.
---

# Component Library

## Navigation patterns
- **Primary nav ≤ 7 items.** More goes into mega menu, drawer, or search.
- **Header variants:** simple (logo + links + CTA), transparent-over-hero,
  mega menu (grouped columns + visual), utility bar (announcement above nav).
- **Mobile:** drawer or bottom bar. Never hide the primary CTA.
- **Sticky header:** only if the page is long and navigation is frequently used.
- **Docs site nav:** sidebar tree + search + version switcher + breadcrumbs +
  previous/next; top bar has product nav and theme toggle.

## Footer
Select by site type from `execution-patterns`. Never a bare row of links.
Include contact, legal, navigation, social, newsletter where relevant.

## De-cluttering an overcrowded page
1. **Count sections.** If more than 9–11 on a landing page, merge or cut.
2. **One job per section.** If a section tries to do two jobs, split it or delete
   the weaker half.
3. **Remove decorative sections** that repeat proof already shown.
4. **Collapse detail** with progressive disclosure (tabs, accordion, "view all").
5. **Cut the imagery** where it does not carry the argument.
6. **Move secondary content** to separate pages (about, contact, docs, pricing).
7. **Check the scroll depth.** If the final CTA is more than 6–8 sections down,
   shorten the page.

## Documentation site anatomy
- **Landing:** search, quick-start cards, popular articles, version selector.
- **Article:** sidebar tree, breadcrumbs, title, TOC, code blocks with copy,
  callouts, feedback widget, previous/next.
- **Search:** typo-tolerant, filters by version and type, empty-state guidance.
- **API reference:** endpoint list, method badges, parameters table, example
  requests, copy button, status banner.
- **Global:** top nav with product links, theme toggle, status link, footer with
  legal and community links.

## Output
A component inventory with states (default/hover/focus/disabled/error/loading),
responsive behavior, and the content each component expects.

## The page-map ceiling rule (resolves section bloat)

A homepage/landing page holds **9–11 sections maximum**. This is a hard ceiling.
When `section-library` proposes more than 11 sections, do not delete the extras
— **promote them to their own pages** and link from the homepage.

### Promotion rule
| Section | Becomes |
|---|---|
| Changelog / release notes | `/changelog` page + persistent top bar link |
| Comparison vs competitors | `/compare` page, linked from pricing |
| Migration guide | `/migrate` page, linked from docs and pricing |
| API / docs teaser | `/docs` page, linked from hero (docs-in-hero pattern) |
| Security / compliance strip | `/security` page, short strip stays on homepage |
| Integration directory | `/integrations` page, logo row stays on homepage |
| Use cases by role | `/use-cases` page, 2–3 cards stay on homepage |
| Customer logo wall | Stays on homepage as proof bar (1 section, not 8) |

### What stays on the homepage
Only sections that answer: what is this, who is it for, why trust it, what does
it cost, what do I do next.

### What moves off
Detail pages, long lists, changelogs, docs, comparisons, migration, security
deep-dives, integration directories.

### Output
The page map is the single source of truth: homepage section list (≤ 11),
secondary pages with their own section lists, and the link path from homepage
to each secondary page.
