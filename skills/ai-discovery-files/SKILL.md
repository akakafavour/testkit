---
name: ai-discovery-files
description: >-
  Create machine-readable files that tell AI systems your identity, services, and brand rules: llms.txt, llms-full.txt, content signals. Use for AI visibility setup. Triggers: llms.txt, AI discovery, AI visibility files, robots.txt AI, machine-readable brand.
---

# AI Discovery Files

## What they are
Machine-readable files at the root of a website that tell AI systems who you
are, what you do, and how to refer to your brand. Think of them as robots.txt
for AI — instead of telling crawlers what to ignore, you tell AI what to get
right.

## The essential file: llms.txt
- Markdown file at `/llms.txt`.
- Contains: brand name, what you do, contact info, key pages with Markdown
  links.
- Created by Jeremy Howard (Answer.AI); adopted by Stripe, Cloudflare, Dell.
- Served with `X-Robots-Tag: noindex` so it doesn't appear in search results
  itself, but helps AI systems represent the business accurately.

## The broader proposal (not a ratified standard)
One published proposal describes up to 10 machine-readable file types across three tiers. Only `llms.txt` has meaningful adoption (Stripe, Cloudflare, Dell have used it). Treat the rest as an emerging convention — do not tell a client they are compliant with a specification that does not exist.
- **Essential**: llms.txt (AI-readable business identity, Markdown)
- **Complete**: additional files covering services, brand rules, FAQs, etc.
- **Full coverage**: all 10 files for ChatGPT, Claude, Gemini, Perplexity,
  Copilot.

## Content signals in robots.txt
Add explicit content-signal directives, e.g.:
`Content-Signal: search=yes, ai-input=yes`
This tells AI systems your content can be used for search and AI input.

## Markdown alternate
Provide a machine-readable Markdown alternate link so AI systems can parse
content cleanly.

## Validation checklist
- `/llms.txt` exists at root, contains Markdown links to core pages.
- robots.txt does not block AI crawlers.
- Content-Signal directive present.
- Brand name/description consistent across llms.txt, schema, and third-party
  profiles.

## Output
llms.txt draft + robots.txt content-signal patch + validation results.
