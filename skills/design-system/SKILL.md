---
name: design-system
description: >-
  Build and document design systems: tokens, components, states, and usage rules. Use when a project needs consistency across pages or a client needs a system to maintain. Triggers: design system, tokens, component library, states, style guide, "make it consistent", design tokens.
---

# Design System

## Token architecture — three tiers
1. **Primitive tokens:** raw values — `blue-500`, `space-16`.
2. **Semantic tokens:** purpose — `color-action-primary`, `color-surface-danger`.
3. **Component tokens:** specific — `button-primary-background`.

Never use a primitive directly in a component. Never name a semantic token by
its color. Tokens are the public API; components consume semantic tokens only.

## Build states before the default
Most designers build default first and bolt on hover, focus, active, disabled,
error, loading as afterthoughts. Reverse that. Every component documents:

**default · hover · focus-visible · active · disabled · loading · error**

If a state is not allowed (e.g. a ghost button with no disabled state), write
that as a rule — do not silently omit it.

## Documentation must answer
- What is this component and when do I use it?
- **When must I not use it?**
- What are its anatomy, variants, and states?
- Where does the implementation live?
- What is its status: stable, beta, deprecated?

Document **intent**, not just values. A value without intent is a guess.

## Component inventory minimum
Button, input, select, checkbox, radio, toggle, link, card, modal, toast,
tabs, table, navigation, empty state, error state, loading skeleton.

## Output
`DESIGN.md` (human) + tokens file (JSON/CSS custom properties) + component
state matrix. One canonical file; update it, never fork it.

## Failure modes
- Tokens named by appearance (`blue-600`) used as semantic roles.
- States documented as "hover: darker" instead of a real token value.
- A style guide with no "when not to use" section — it becomes decoration.

## Token governance as a CI gate (not advisory)

Use the DTCG model: primitive → semantic → component, with mode-aware values.
Minimum modes: light, dark, high-contrast light, high-contrast dark.

### Validators that must pass
| Gate | Catches |
|---|---|
| Token validity + alias resolution | broken aliases, missing dark mode values |
| Contrast (token pairs) | text/action/border pairs below WCAG AA |
| State-aware WCAG | real computed contrast of every interactive element in default/hover/focus, light + dark |
| axe-core accessibility | ARIA, roles, labels, landmarks, accessible names |
| No floating tokens | `var(--x)` used but not defined in theme |
| Hardcode check | raw hex or raw px inside components |
| Interactive completeness | every interactive element defines hover/active/focus-visible/disabled in every mode |
| Real headless measurement | sample page measured in light + dark |

**Rule:** never report a quality number you did not measure. All gates run as
one all-or-nothing reproducible check in CI. Print `N/N = 100%` or the exact
failures.
