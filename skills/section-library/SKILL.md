---
name: section-library
description: >-
  Choose website pages and sections by site type — portfolio, business, SaaS, e-commerce, booking, funnel, email, blog, event, nonprofit — including sections unique to each type. Use when planning a site or when sections feel generic. Triggers: website sections, page map, what sections do I need, portfolio, store, booking page, funnel, email template, SaaS site, business site.
---

# Section Library

## Rule zero
**Do not start from a generic section list.** Start from the **site type**.
Each type has required pages, required sections, optional sections, and
**unique sections** that only that type needs.

## Step 1 — Identify the site type
Ask or infer from the brief:
- Portfolio / personal brand
- Business / service / agency site
- SaaS / product marketing site
- E-commerce / store
- Booking / reservation
- Funnel / lead-gen / squeeze page
- Landing page (single offer)
- Email template (transactional or campaign)
- Blog / publication / resource hub
- Event / conference / launch
- Nonprofit / community / donation
- Documentation / help center
- App / web app UI (not a website — route to `screen-mapper`)

If the project mixes types (e.g. SaaS + store + docs), map each separately and
pick one primary.

## Step 2 — Select sections by type

### Portfolio / personal brand
Required: hero with identity, selected work grid, case study detail, about,
services/offer, testimonials, contact, footer.
Unique: **work index with filters**, **case study deep-dive layout**, **"currently
available" status**, **press/features list**, **speaking or writing**, **download CV**,
**hire me / availability block**.

### Business / service / agency
Required: hero with offer, services, process, proof/case studies, pricing or
ranges, about/team, contact, footer.
Unique: **service area / coverage map**, **before-after slider**, **team grid with
roles**, **certifications/insurance badges**, **emergency/contact strip**,
**quote calculator**, **location cards with hours**, **FAQ by service**.

### SaaS / product marketing
Required: hero with product visual, proof bar, problem, how it works, features/
showcase, pricing, FAQ, final CTA, footer.
Unique: **interactive product tour**, **integration directory**, **changelog /
release notes**, **API/docs teaser**, **security & compliance strip**,
**status page link**, **free tool / calculator**, **migration guide**,
**comparison vs competitors**, **customer logo wall**, **use-case by role**.

### E-commerce / store
Required: storefront, category page, product page, cart, checkout, account,
footer.
Unique: **product page** (gallery, variants, size guide, reviews, shipping
estimator, cross-sell, "complete the look"), **collection banner**, **cart
drawer**, **search with filters**, **wishlist**, **order tracking**, **returns
portal**, **loyalty/rewards**, **lookbook**, **UGC gallery**, **bundle builder**.

### Booking / reservation
Required: hero with service, availability picker, service/menu list, confirmation,
footer.
Unique: **calendar/time slot selector**, **staff or room selector**, **deposit/
payment step**, **cancellation policy block**, **intake form**, **reminder/
confirmation screen**, **location & hours**, **gift card / voucher**.

### Funnel / lead-gen / squeeze page
Required: one promise, one form, proof, objection handling, thank-you page.
Unique: **opt-in form**, **lead magnet visual**, **urgency/scarcity block**
(truthful only), **thank-you / next-step page**, **quiz or assessment step**,
**upsell/downsell page**, **webinar registration**, **testimonial wall**,
**countdown or deadline block**.

### Landing page (single offer)
Required: hero, offer, proof, pricing/offer block, FAQ, CTA.
Unique: **offer stack**, **guarantee block**, **order form**, **comparison
table**, **urgency strip**, **video sales block**.

### Email template (transactional or campaign)
Required: header, body, one CTA, footer with unsubscribe/address.
Unique: **receipt/order summary**, **shipping updates**, **password reset**,
**welcome sequence**, **abandoned cart**, **re-engagement**, **plain-text
fallback**, **preheader**.

### Blog / publication
Required: index, article template, category/tag, author, footer.
Unique: **featured post**, **reading time**, **table of contents**, **related
posts**, **newsletter embed**, **series navigation**, **comments**, **search**.

### Event / conference / launch
Required: hero, schedule, speakers, location/venue, tickets, FAQ, footer.
Unique: **agenda timeline**, **speaker cards with bios**, **venue map**,
**ticket tiers**, **sponsor grid**, **session replay**, **countdown**.

### Nonprofit / community / donation
Required: mission, impact, programs, donate, about, contact, footer.
Unique: **donation amount selector**, **impact metrics**, **program cards**,
**volunteer signup**, **transparency/financial report**, **stories**, **event
calendar**, **partner logos**.

### Documentation / help center
Required: landing/index, article, search, navigation, footer.
Unique: **sidebar tree**, **version switcher**, **code blocks with copy**,
**API reference**, **troubleshooting tree**, **feedback widget**, **status
banner**.

## Step 3 — Every section needs a visual decision (not necessarily an image)
Every section makes one deliberate visual choice: real image/screenshot, illustration or SVG, 3D/mockup, procedural texture, or a strong typographic treatment. **Whether a section carries an image is decided by `section-diet`**: pricing tables, FAQ, legal, and utility bars do not need imagery; hero, showcase, and proof sections usually do. Never add an image to satisfy a rule.

## Step 4 — Output
A page map with:
- site type(s) selected
- required pages
- required sections per page
- unique sections per type
- asset required per section
- which skill produces the asset
- which sections are P0 / P1 / P2

## Rule
If a section is not in a generic list but the site type needs it, include it
and mark it as **type-unique**. Do not flatten every site into hero → features
→ FAQ → CTA.

## Pointer for hero/showcase
When a hero or showcase section is being evaluated for video, parallax, 3D, or
masking, load `immersive-media` before choosing the technique. It decides
whether the immersive move earns its place, the fallback, and the performance
budget.
