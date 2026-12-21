---
name: money
description: >-
  Payments invariants and scenario patterns — checkout, subscriptions,
  webhooks, refunds, entitlement. Use when the user says "add payments",
  "Stripe/Paystack/Flutterwave", "subscriptions", "why was this customer
  charged", or before charging real users for the first time.
license: MIT
allowed-tools: Bash Read Grep
---

# Money Skill (Payments Invariants)

Money bugs are silent, compounding, and trust-ending: the double
charge, the paid user locked out, the refund that never landed, the
webhook processed twice. This skill declares payments invariants
before integration code and proves them with scenarios against the
provider's test/sandbox mode — Stripe, Paystack, Flutterwave, or any
provider; the invariants are provider-agnostic, the host agent drives
the provider's dashboard/API/MCP with the user's own credentials, and
no live keys or real card data ever enter evidence or a sandbox.

## Invariants to declare (adapt, then make them exact)

- **Entitlement follows payment, exactly once.** A successful payment
  grants the purchased access once; a failed payment grants nothing;
  access ends when the subscription truly ends, not before.
- **Webhooks are authenticated and idempotent.** Signature verified,
  timestamp tolerance enforced, replayed events are no-ops, out-of-order
  events converge to the provider's final state, duplicate deliveries
  never double-grant or double-charge.
- **Amounts are server-decided.** Prices, quantities, discounts, and
  currency come from server records, never from client input. The
  charged amount equals the quoted amount, in the declared currency,
  with tax/fees handling stated.
- **Refunds and disputes unwind cleanly.** Refund revokes or adjusts
  entitlement per policy; partial refunds prorate as declared; dispute
  state is visible to the operator, not discovered by email.
- **Trials and renewals obey the clock.** Trial start/end, grace
  periods, dunning retries, and renewal charges follow declared
  schedule — proven with `TESTKIT_FAKE_NOW` time jumps, not by waiting
  14 days.
- **The ledger reconciles.** App records and provider records agree:
  every charge has an order, every order a state, mismatches surface
  as findings with receipts, not month-end surprises.

## Scenario patterns

1. Happy-path checkout in provider test mode → entitlement granted,
   receipt shows order/charge/entitlement chain.
2. Webhook replay: deliver the same signed event twice → second is a
   no-op; deliver refund before payment-success (out of order) → final
   state correct.
3. Forged webhook: bad signature, stale timestamp → rejected, logged,
   no state change.
4. Price tampering: client submits altered amount/plan → server
   charges the declared price or rejects.
5. Double-submit checkout (double click, retry, two tabs) → one charge.
6. Trial expiry via fake-now jump → access ends, upgrade path works;
   failed renewal → grace behavior, then downgrade, never silent
   deletion of user data.
7. Refund → entitlement adjusted per policy; dispute webhook →
   operator-visible state.

## Rules

- Test mode only for scenarios. A scenario that needs a live key is
  misdesigned; redesign it.
- Card data never touches the app or evidence; hosted checkout /
  provider elements only, PCI scope stated in `decisions.md`.
- Money findings are P0 by default in triage. Downgrading one requires
  a human's written risk acceptance.
- Provider dashboards are witnesses, not oracles: what the app
  believes and what the provider believes are compared, and the
  difference is the finding.
