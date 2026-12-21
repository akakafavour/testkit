---
name: information-architecture
description: >-
  Organize content and navigation so users can find and understand it. Use for site maps, navigation, menus, taxonomies, search, and content structure. Triggers: IA, sitemap, navigation, menu structure, taxonomy, categories, "where does this go", search, findability.
---

# Information Architecture

## The core principle
Match the user's mental model, not the org chart and not the feature list.

## The four IA questions
1. **What does the user need to find?** — real user goals and vocabulary, not internal terms.
2. **How do they expect it grouped?** — card sort, tree test, or read the language they already use.
3. **How deep should it be?** — shallow is better; cap primary navigation at 5–7 items.
4. **How do they search or browse?** — both paths must exist; search must handle synonyms.

## Build process
1. Inventory existing content/pages.
2. Group by task and mental model (not by department).
3. Label with customer vocabulary — test with a 5-second naming check.
4. Build a sitemap (boxes + lines) with hierarchy depth visible.
5. Define navigation: global, local, contextual, utility, footer.
6. Define search behavior: scope, results type, empty/no-result state.
7. Run a tree test with 5–8 users before design.

## Rules
- **Primary nav ≤ 7 items.** More belongs in progressive disclosure or search.
- **Labels are nouns**; actions are verbs.
- **One name per concept** (matches `ux-writing`).
- **Breadcrumbs** for anything deeper than two levels.
- **No dead ends** — every page has a way forward.
- **URLs are structure** — readable and stable.
- **Search must have empty, no-result, and typo-tolerant states.**

## Failure modes
- Navigation that mirrors the company org chart.
- Six labels that overlap in meaning.
- Deep nesting (>3 levels) to solve a grouping problem.
- "Resources" and "More" as navigation items.
- Search that returns nothing useful and no fallback.

## Output
Sitemap, navigation spec, taxonomy list, search behavior spec, and a
tree-test result summary with fixes.
