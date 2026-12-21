---
name: launch
description: >-
  Pre-launch readiness: analytics correctness, funnel sanity, privacy/legal
  basics, domain and email deliverability, uptime wiring. Use when the user
  says "launch", "go live", "public beta", "Product Hunt", "announce", or
  before the first real users arrive.
license: MIT
allowed-tools: Bash Read Grep
---

# Launch Skill (Provable Launch Readiness)

Launch day failures are rarely code failures; they are the unproven
surroundings — analytics firing twice, signup emails in spam, no
privacy policy, a domain with broken DNS, nobody alerted when it falls
over. This skill declares launch invariants and proves them before
the announcement, with the host agent operating dashboards, DNS tools,
and browser checks.

## Prove before announcing

1. **Analytics correctness.** Core events (signup, activation,
   purchase, primary action) fire exactly once, with declared
   properties, in the right environment — verified in sandbox/staging
   against the analytics tool's own debug view, not assumed from code.
   Funnel steps reconcile: counts decrease sensibly, no step is
   secretly double-counting or missing.
2. **Email deliverability.** SPF, DKIM, and DMARC records present and
   valid for the sending domain; transactional mail (verify, reset,
   receipt) lands in inbox at major providers in a live test; bounce
   and complaint handling wired; unsubscribe works where required.
3. **Domain and TLS.** Apex/www behavior declared and correct,
   certificates valid with renewal automated, redirects canonical,
   staging subdomains not publicly indexable or reachable by accident.
4. **Privacy and legal basics.** Privacy policy and terms published
   and matching actual data practices; cookie consent where required;
   account/data deletion path works end to end (proven as a scenario,
   see `identity`); data export path works; subprocessors list honest.
   This skill checks existence and consistency — it is not legal
   advice, and jurisdiction questions go to a human professional.
5. **Support and status.** A human can be reached (support email/form
   tested), status/uptime monitoring wired to an alert a person
   actually receives (see `instrument`), and an incident first-response
   note exists: who looks, where logs live, how to roll back.
6. **Capacity honesty.** Load ramp proven to a declared multiple of
   expected launch traffic in the sandbox; rate limits and abuse
   controls on signup/expensive endpoints; cost alarms set so a viral
   day is a celebration, not an invoice ambush.
7. **Rollback and kill switches.** Previous version redeployable,
   feature flags for risky launch features, announcement can be
   paused. Rehearsed once, receipted.

## Launch verdict

Report as a checklist with verdicts: each item `PASSED` with evidence,
`NOT_PROVEN`, or consciously deferred with a named risk owner. Launch
blockers are declared in advance (payments unproven, deletion path
broken, no alerting) versus launch advisories. The human launches;
TestKit makes sure they launch knowing exactly what is unproven.

## Rules

- No dark patterns in launch flows: consent, pricing, and cancellation
  clarity are checked like correctness, because regulators and users
  will check them too.
- Launch metrics definitions are written down before launch (what
  counts as signup/activation), so day-one numbers cannot be
  reinterpreted into success.
- Post-launch, the first incident and the first funnel surprise become
  lessons via `compound`, and launch invariants graduate into the
  operate watch list.
