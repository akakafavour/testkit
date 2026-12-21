---
name: pricing-and-monetization
description: >-
  Choose the pricing model for the product type, then design plans, free tier,
  and pricing page. Developer tools/API (per-call, credits, usage, seat,
  open-core), SaaS (seat/workspace/usage/hybrid), AI products (credits, cost
  pass-through), marketplace take-rate, consumer, agency/service. Use when a
  product needs a pricing model, tiers, free plan, trial logic, or risk
  reversal. Triggers: pricing model, pricing page, plans, tiers, freemium,
  free trial, free plan limits, API pricing, credits, usage-based, take rate,
  spend cap, billing, monetization, "how much should we charge", upgrade path.
---

# Pricing & Monetization

## Rule zero
Pricing is a **product decision**, not a table on a page. Choose the model before
designing the page. The product type decides the mechanism: a developer tool
charges by API call or credit, a workspace SaaS by seat or workspace, a
marketplace by take-rate. Copying another category's model is the most common
pricing mistake.

## Step 1 — Classify the product, pick the mechanism

### Developer tool / API / infrastructure
- **Per-call / per-unit usage** — $ per 1k requests, per GB, per build minute.
  Fits when cost scales with calls and value is machine-consumed. Needs a
  usage dashboard, spend alerts, and a hard cap option; surprise bills kill dev trust.
- **Credits** — prepaid units that abstract variable costs (a run, a generation,
  a sandbox hour). Fits when underlying cost varies per action. Publish the
  credit cost per action internally; show users a balance and burn rate, not
  raw provider prices. Credits expire or roll over — decide and state it.
- **Usage tiers** — bundled allowances (10k/100k/1M calls) with overage rate.
  Predictability for buyers, margin protection for you.
- **Seat** — per developer. Fits tools humans sit in (IDE, dashboard, review),
  not headless APIs.
- **Open-core** — free open-source core, paid cloud/team/enterprise layer
  (hosting, SSO, audit, support). Fits when adoption and trust are the wedge
  and the paid layer is operational, not feature-hostage-taking. Never move a
  previously free core feature behind the paywall.
- **Hybrid default for dev tools:** free tier with real limits → usage or
  credits for scale → seat/workspace plan for teams → enterprise (SSO, SLA,
  VPC/self-host). Self-hosted edition is free or licence-priced, never metered
  by your cloud.

### SaaS (business software)
- **Per seat** — value scales with people. Watch seat-sharing and the
  "only admins pay" leak; define who counts as a seat.
- **Per workspace/client** — value scales with clients or projects managed
  (agency tools). Seat add-ons priced separately, cheaper than a workspace.
- **Usage** — value scales with volume (messages, contacts, records).
- **Hybrid** — base plan (workspaces/seats) + capped usage or credits for the
  expensive action (AI generation, sends). Flat price + hard cap in writing
  beats a meter users fear.
- Annual discount real (2 months free is the norm); monthly stays available —
  forcing annual early suppresses conversion in cash-tight markets.

### AI products
- Your COGS is real per action: model tokens, image/video generation, sandbox
  compute. Price must clear COGS at the heaviest plausible user, not the average.
- **Credits** are the standard abstraction: 1 credit = a defined action cost
  band. Set credit prices from measured provider cost × margin (≥3x on
  generation, more on cheap text), recheck when provider prices move.
- **Cost pass-through / BYOK** — user brings their own API key; you charge for
  the product layer only. Fits self-hosted and pro/technical tiers. Never
  offer BYOK on managed SaaS if credits are the business model — pick one.
- Free tier gets text/cheap actions only; expensive generation is paid-only.
  A free tier that burns GPU money is a subsidy, not acquisition.
- Cache, route to cheaper models for cheap tasks, and cap per-user burn —
  margin is engineered, not just priced.

### Marketplace / platform
- **Take-rate** — % of transaction value. Rate must match value delivered:
  discovery + trust + payment + guarantee. Pure listing = low single digits;
  full transaction with protection = 10–30%. State who pays (buyer, seller, split).
- Add subscription for power sellers only after transaction revenue works.
- Watch disintermediation: if parties can bypass you after first match, the
  fee must buy ongoing value (escrow, logistics, repeat demand), not just intro.

### Consumer
- **Subscription** when value recurs weekly; **one-time** when it doesn't —
  forcing subscription on a one-off utility breeds refunds and 1-star reviews.
- **IAP / consumables** for games and creation tools; respect platform fees
  (15–30%) in the price, sell on web where allowed to keep margin.
- Free tier or trial is near-mandatory; consumer WTP anchors are low and set
  by entertainment substitutes, not by your costs.

### Agency / service / productised service
- **Retainer** for ongoing outcomes, **fixed package** for defined deliverables,
  **product + service hybrid** (software fee + done-for-you setup/management).
- Price the outcome or the slot, not hours, once delivery is repeatable.
- Software built for clients can become the product: charge clients the
  service, charge the market the tool.

## Step 2 — Choose the value metric
The unit you charge on must grow as the customer gets more value: seats,
workspaces, API calls, credits burned, transactions, records, outcomes.
Test: if a customer 10x's their usage and their bill doesn't move, you're
undercharging; if their bill 10x's and value doesn't, they'll churn.
One primary metric. Two is a hybrid with a cap. Three is a spreadsheet nobody
can predict — simplify.

## Step 3 — Unit economics before the number
- **COGS per user/month:** infra, AI/API cost, payment fees (~3–5% + fixed),
  support time. Compute at median and at 90th-percentile usage.
- **Gross margin floor:** SaaS ≥70%, AI/usage products ≥50% after COGS,
  marketplace take-rate must clear payment + fraud + support cost per order.
- **Price floor** = COGS ÷ (1 − target margin). Below this, growth loses money.
- **Price ceiling** = value created (time saved, revenue gained, cost avoided)
  × a fair share (10–30%). Price between floor and ceiling, anchored by market.
- **Break-even users** = fixed costs ÷ (price − COGS). If that number is
  larger than the reachable market, the model is wrong, not the marketing.
- LTV ≥ 3× CAC or the channel/model pair doesn't work.

## Step 4 — Plan the free plan (or trial) deliberately
Free is a budgeted acquisition channel, not generosity:
- **What free gets:** the core loop working end-to-end, with one clear limit
  on the value metric (workspaces, calls, credits, records). Cripple the
  scale, not the experience — a free tier that can't prove value converts nobody.
- **Conversion trigger:** the moment of success that hits the limit — second
  workspace, credit balance empty mid-task, team invite. Design onboarding to
  reach that moment fast (see onboarding-and-activation).
- **Cost ceiling:** max COGS per free user per month, set in advance. No
  expensive generation, no unlimited anything, rate limits on.
- **Abuse controls:** email/phone verification where cost demands it,
  disposable-domain and multi-account checks, free credits don't stack.
- **Math:** free→paid conversion (2–5% typical self-serve) × paid margin must
  cover free COGS + support. If not, shrink free or switch to trial.
- **Trial instead of free** when value is felt in days and COGS per user is
  high: full product 7–14 days, no card unless conversion data says otherwise.

## Step 5 — Set the number
- **Anchor:** list 3–5 competitors' real prices for the same job. Price inside
  the band unless differentiation justifies outside it — and say why on the page.
- **Value check:** price ≤ 10–30% of quantified value created. If you can't
  quantify value, your positioning isn't done (see offer-and-positioning).
- **WTP tests before building billing:** Van Westendorp survey, fake-door
  pricing page, concierge pre-sale, founding cohort at a stated price.
  A price nobody has paid is a hypothesis.
- **Tier structure:** entry tier priced for the solo/small buyer, middle tier
  is the target (most buyers land here), top tier anchors and serves power users.
- **Raise-price triggers:** conversion too high (>40% trial→paid suggests
  underpricing), margin squeezed by COGS, new value shipped. Grandfather
  existing users or give long notice — never surprise-raise.
- Round numbers for humans ($15, $45), precise numbers only for usage units.

## Step 6 — Africa / Nigeria payment reality
- **Rails:** Paystack/Flutterwave for local cards and transfers; Stripe where
  available for international. Offer bank transfer — card penetration and
  card failure rates make card-only a conversion leak.
- **Currency:** price in USD for global SaaS, show local equivalent; price in
  naira for local-market products. Revisit naira prices when FX moves
  materially; state the review cadence.
- **Cash flow:** monthly billing converts better than annual where income is
  irregular; annual discount still offered, never forced.
- **Failed payments:** dunning with retries + WhatsApp/email nudges, grace
  period before lockout, downgrade-not-delete on lapse.
- **Free tier matters more** where card access is the barrier: free → transfer/
  local-card upgrade path must exist without an international card.
- Taxes/VAT and invoice needs for business buyers: receipts and invoices
  downloadable from day one.

## Worked examples

### Showcall — workspace SaaS + AI credits (hybrid)
Social-media operations app, Business and Agency modes. Value metric is the
**workspace** (one workspace = one client brand), seats are secondary, AI usage
is the expensive action — so: base plan on workspaces + capped credits.
- Free $0: 1 workspace, 50 credits. WhatsApp interface included on every plan
  including Free — the channel is the wedge, never the paywall. Image
  generation is paid-only (free never burns generation COGS).
- Solo $15: 3 workspaces, 1,000 credits. Agency $45: 10 workspaces, 5 seats,
  4,000 credits, team/client invites, **no white-label**. Pro $100:
  25 workspaces, 15 seats, 12,000 credits, white-label. Custom: contact us.
- Extra workspace/seat add-ons $5 — cheaper than upgrading a tier, so growth
  doesn't force a plan jump.
- Credits charged on success only; per-action credit prices never shown in UI —
  usage bar and fair-use limits only. SaaS is managed AI + credits, no user
  API keys; BYOK exists only in the free self-hosted edition. Pick one model
  per edition, never both.
- Lesson: gate the expensive action (generation) and the agency feature
  (white-label), not the core loop or the channel. Prices are hypotheses until
  founding customers pay them.

### TestKit / Verdictdock — open-core dev tool + cloud usage
Deterministic verification gate for agent-written code. Value metric is the
**verification run**; COGS is sandbox compute (~$0.166/hr for 2 vCPU/4 GiB,
so a typical run costs $0.01–0.02). Local engine is the free wedge, cloud
sandbox is the paid convenience.
- Local: free forever, open-source, runs on the user's machine with measured
  hardware caps. Never metered, never feature-hostaged.
- Cloud Free: 30 runs/month, no card — enough to feel the gate block a bad
  ship; COGS ceiling ≈ $0.60/user/month worst case, budgeted acquisition.
- Solo $12/month: 300 runs. Team $39/month: 1,500 pooled runs. Overage
  $0.05/run — roughly 3x run COGS, stated in advance with spend caps/alerts
  so no surprise bill.
- BYO sandbox is an advanced/Team option, not the headline: managed cloud is
  the promise, especially for lightweight machines.
- Lesson: dev tools price the unit of work (run/call/credit), keep the local/
  open core genuinely free, and set free-tier limits from measured COGS, not
  from what competitors give away.

## The five shapes (pick one primary)
1. **Flat / subscription** — one price, predictable. Good for small teams; risks
   undercharging heavy users.
2. **Usage-based** — pays for what they use. Low entry barrier; unpredictable bills
   scare buyers — add caps and alerts.
3. **Freemium** — free forever tier + paid. Great for acquisition; expensive to
   support and can attract non-buyers.
4. **Free trial** — full product for X days, then pay. Best when value is felt
   quickly; needs a clear conversion moment.
5. **Hybrid** — flat base + capped usage/credits (flat price + hard cap in writing).

## Freemium vs trial — design differences
- **Freemium:** free tier must be useful, not a demo. Define the exact limit
  (projects, seats, requests, bandwidth) and the upgrade trigger.
- **Trial:** full value for 7–14 days. The "aha moment" must happen inside the
  trial; design onboarding to force it early. Do not require a card unless
  conversion research says so.

## The pricing page anatomy
1. **Headline that names the buying model** ("Flat pricing, with the cap in writing").
2. **Plan comparison** — 2–4 plans max, one recommended/featured.
3. **Billing toggle** — monthly / annual with a real discount.
4. **What is included in every plan** (baseline trust).
5. **The cap / limit explained in plain language** — what happens at the limit.
6. **Calculator** — only if it actually reflects the model; never a fake slider.
7. **Objection handling** — cancellation, refund, migration, lock-in.
8. **Risk reversal** — trial, guarantee, cancel anytime, no card.
9. **Enterprise / contact tier** — only if the product needs it.

## Pricing rules
- **Max 3 paid tiers + free/trial + enterprise.** More confuses.
- **Name the buyer, not the feature** (Solo, Team, Scale).
- **One recommended plan**, clearly marked.
- **Never fake a calculator** — if traffic does not change the bill, show a flat
  "ceiling" comparison, not a slider that prints the same number.
- **Every price needs a unit** ($/month, $/seat, $/1k requests).
- **State what happens at the cap**, and what happens when the user outgrows it.
- **Annual discount must be real** and shown as a percentage or months free.
- **Never expose per-action provider costs** in UI; show balance, allowance,
  and what happens at zero.
- **Price is versioned:** changes apply to new users first; existing users
  grandfathered or notified with a stated date.

## Output
Pricing architecture doc: product type, mechanism, value metric, unit
economics (COGS, margin, floor/ceiling, break-even users), tiers and limits,
free plan design (limit, trigger, cost ceiling, abuse controls), WTP evidence,
payment rails/currency, billing toggle, risk reversal, and the page section list.

## Boundaries
- `onboarding-and-activation`: when the trial starts, where the paywall sits,
  and how the limit is reached in the flow.
- `money`: payment invariants — checkout, webhooks, entitlement, refunds.
  This skill decides what to charge; money proves charging works.
- `market-and-icp-research`: competitor set and buyer evidence feeding anchors.
- `offer-and-positioning`: the value story the price must match.
