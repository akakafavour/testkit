---
name: archetypes
description: >-
  App-type blueprints that shape design and invariants: payments/fintech, e-commerce, SaaS multi-tenant, marketplace, social/community, content/media, AI app, internal tool, personal/single-user. Use during interview and system design when the user says what they are building, asks "what does a payment app need", or when invariants must fit the kind of product.
license: MIT
allowed-tools: Read Grep Bash
---

# Archetypes Skill (Design Fits the App Type)

A payment app, a shop, a personal tool, and a social network fail in
different ways, so they must be designed and proven differently. This
skill gives each app type its non-negotiable invariants, canonical
data sketch, critical flows, scale path, and deliberate non-goals.
The agent picks the archetype with the user during `interview`,
blends when hybrid (a marketplace with payments is two archetypes,
and both invariant sets apply), and feeds the result to
`system-design` and `architect`. Archetype invariants are candidates
the user confirms — never silently imposed, never silently dropped.

## Payments / fintech

- **Never break:** money is conserved (double-entry thinking: every movement has a source, destination, amount, currency, state); no double-charge, no lost webhook, balances derivable from an append-only ledger, idempotency on every money-moving request.
- **Data sketch:** accounts, ledger entries (immutable), transactions with state machine (initiated -> pending -> settled/failed/ reversed), provider references, reconciliation records.
- **Critical flows:** charge, webhook settlement (signature, replay, out-of-order), refund, payout, dispute, reconciliation against provider reports.
- **Scale path:** correctness before throughput; queue settlement, partition ledger by time, shard only on proof.
- **Compliance/security:** never store raw card data (provider hosted fields/tokenization), KYC/AML by jurisdiction, audit trail on every state change, secrets and webhook keys rotated.
- **Do not build:** your own card vault, float arithmetic for money, balance as a mutable number with no ledger behind it.
- Pairs with `money` and `identity` skills; scenarios use provider test modes and fake-now for settlement timing.

## E-commerce

- **Never break:** price charged equals price shown, inventory never oversells under concurrency, order state machine is honest (paid != shipped != delivered), refunds restock correctly.
- **Data sketch:** products/variants, prices (with history), carts, orders + line items (price snapshot at purchase), inventory reservations with expiry, shipments, returns.
- **Critical flows:** browse/search, cart, checkout with reservation, payment webhook, fulfillment, returns/refunds, abandoned-cart recovery.
- **Scale path:** cache catalog hard, queue order emails/labels, reserve-then-pay to survive flash sales; search engine when catalog + faceting outgrow database FTS.
- **Compliance/security:** tax/VAT rules by region, PCI via provider, address/personal data protection, fraud signals on checkout.
- **Do not build:** custom payment processing, inventory counts updated by read-then-write without atomicity.

## SaaS multi-tenant

- **Never break:** tenant isolation (tenant B can never read or write tenant A's data — probed as scenarios), billing state matches entitlement, seats/roles enforced server-side, data export and deletion actually work.
- **Data sketch:** tenants/workspaces, users + memberships + roles, subscription + plan + usage counters, tenant-scoped domain tables (tenant_id everywhere, row-level security as backstop).
- **Critical flows:** signup/onboarding, invite, role change, upgrade/downgrade/cancel, usage metering, admin impersonation (audited or forbidden).
- **Scale path:** shared schema first; noisy-neighbor limits; per-tenant rate limits; partition by tenant only on proof.
- **Compliance/security:** SSO expectations by segment, audit logs, backups per tenant restore story, subprocessors listed.
- **Do not build:** white-label, custom domains, or enterprise SSO before a paying customer demands them.

## Marketplace

- **Never break:** both sides' money and trust — escrow/hold states honest, seller payout only after conditions, ratings cannot be forged or bought silently, disputes have a resolution path.
- **Data sketch:** buyers, sellers, listings, orders with split payments (platform fee, seller share), reviews tied to completed orders, dispute cases.
- **Critical flows:** list, discover/search, transact, fulfill, review, dispute, payout.
- **Scale path:** search quality is the product; queue notifications; fraud/abuse tooling grows with volume.
- **Compliance/security:** seller KYC/tax reporting, prohibited-goods policy, payment splitting via provider Connect-class features.
- **Do not build:** both sides perfectly — liquidity on one side first; no custom escrow ledger before provider tooling is exhausted.

## Social / community

- **Never break:** privacy boundaries (private means private in every query path, including search and notifications), block/mute actually sever contact, moderation actions are audited and reversible.
- **Data sketch:** users, follows/relationships, posts, comments, reactions, reports/moderation queue, notification records.
- **Critical flows:** post, feed, follow, report/block, notification delivery, account deletion cascading correctly.
- **Scale path:** feed fan-out chosen deliberately (read-time merge first; write-time fan-out only on proof), cache hot profiles, queue notifications; media through CDN/object storage.
- **Compliance/security:** abuse/spam defenses, CSAM/illegal-content process where applicable, age gates by jurisdiction.
- **Do not build:** algorithmic ranking before chronological works; real-time everything before polling/SSE proves insufficient.

## Content / media

- **Never break:** published means reachable (URLs stable, redirects on slug change), drafts never leak, media processing never loses the original, paywall state matches entitlement.
- **Data sketch:** content items + revisions, taxonomy/tags, media assets + renditions, authors/roles, subscriptions if paid.
- **Critical flows:** author/publish, search, subscribe/paywall, media upload/transcode, RSS/sitemap/SEO surfaces.
- **Scale path:** CDN and cache are the architecture; static generation where possible; queue transcoding.
- **Compliance/security:** copyright/DMCA process, image rights, accessibility of media (captions/alt text) as invariants.
- **Do not build:** a custom CMS when the archetype is really a blog; video infrastructure before audience exists.

## AI app

- **Never break:** cost per user is bounded (token/credit budgets enforced server-side), user data sent to providers is disclosed and consented, outputs that act (send, publish, spend) require approval, provider outage degrades honestly.
- **Data sketch:** users, conversations/jobs, usage ledger (tokens, cost), provider keys (server-side only), evaluation sets.
- **Critical flows:** prompt -> streamed response, tool actions with approval, usage metering, fallback model/provider, abuse limits.
- **Scale path:** queue long jobs, cache embeddings/results where lawful, stream responses; rate-limit by cost, not just requests.
- **Compliance/security:** prompt-injection defenses on tool use, PII handling in prompts/logs, provider terms per data class.
- **Do not build:** fine-tuning before evaluation proves prompting insufficient; autonomous spending/sending without approval gates.

## Internal tool

- **Never break:** access limited to the team (SSO/domain allowlist), destructive actions confirmed and audited, data exports logged.
- **Data sketch:** domain tables mirroring the business process, users/roles, audit log.
- **Critical flows:** the one workflow it exists for, bulk actions with undo, reporting/export.
- **Scale path:** almost never the problem; optimize for change speed and correctness, not throughput.
- **Compliance/security:** least-privilege database access, no public signup, secrets managed centrally.
- **Do not build:** public-facing polish, multi-tenancy, or a design system — ship the workflow.

## Personal / single-user app

- **Never break:** the owner's data is backed up and exportable, auth protects it even though "only I use it" (it is still on the internet), running cost stays near zero.
- **Data sketch:** the domain, one user, settings; local-first or single-database simplicity is a feature.
- **Critical flows:** the daily-use loop, backup/restore, export.
- **Scale path:** none planned — and that is a recorded decision with a revisit trigger, not an oversight.
- **Compliance/security:** strong auth/passkey, HTTPS, updates; privacy by not collecting what is not needed.
- **Do not build:** accounts for imaginary users, admin panels, analytics, or scale machinery. Boring and finished beats impressive and abandoned.

## Using an archetype

Record the choice (and blends) in `.testkit/brain/system-design.md`;
copy its never-break list into candidate invariants for `architect`
to confirm with the user; let its critical flows seed the first
scenarios; let its do-not-build list guard scope during build —
when the agent proposes building a listed non-goal, it must cite the
user decision that overrode the archetype.
