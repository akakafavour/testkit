---
name: email-design
description: >-
  Design transactional and marketing email that renders across clients and dark mode. Use for newsletters, receipts, onboarding email, and campaigns. Triggers: email, newsletter, transactional email, dark mode email, "email looks broken", HTML email.
---

# Email Design

## The constraints are the design
Email clients are not browsers. Use **table-based layout**, **inline CSS**,
and a single-column width around **600px**. Assume CSS support is partial.

## Dark mode
- `prefers-color-scheme: dark` is an **enhancement, not a guarantee**. Gmail
  apps and full-inversion clients rewrite or ignore it.
- Test separately for: Outlook desktop, Gmail web, Gmail app, Apple Mail,
  Yahoo. Outlook applies its own dark-mode logic.
- Keep a light-mode design that survives inversion: do not rely on a
  background image for text legibility. Text can become illegible when
  foreground colors invert but backgrounds do not.
- Check button contrast in both modes — the CTA is the first thing to break.

## Build rules
- **Bulletproof buttons** (table + inline styles), not CSS-only buttons.
- Alt text on every image; the email must still make sense with images off.
- **Plain-text fallback** for every send.
- Preheader text that adds to the subject line, not repeats it.
- One primary CTA. Secondary links are text links.
- Image-to-text ratio: do not send an email that is one big image.

## Output
HTML + plain-text version + a client test list with results.

## Failure modes
- Background images carrying the message.
- Relying on web fonts that do not load.
- No plain-text version.
- Dark mode untested in Outlook.
