---
name: security
description: >-
  Coverage-ledger security audit of the app. Use when the user says "is this
  secure", "security check", "audit for vulnerabilities", before launch,
  after adding auth/payments/uploads, or when handling user data for the
  first time.
license: MIT
allowed-tools: Bash Read Grep
---

# Security Skill (Coverage-Ledger Audit)

Security advice is cheap; security coverage is the product. This skill
audits by attack class against a ledger, so "we checked security"
always answers: which surfaces, which classes, what verdict, what
evidence. The host agent operates the tools (browser, MCP, CLIs,
scanners it already has); TestKit records verdicts and turns confirmed
holes into permanent scenarios.

## Procedure

1. **Map the attack surface.** Run `testkit map`, then inventory: public
   routes, authenticated routes, admin surfaces, webhooks, file
   uploads, background jobs, third-party integrations, and where
   secrets live (names and locations, never values). Mark trust
   boundaries: anonymous → user → admin → tenant A vs tenant B →
   platform.
2. **Hunt by attack class** across every surface in the ledger:
   - Authentication bypass, weak session handling, reset-token flaws.
   - Authorization and tenancy: IDOR, missing role checks, cross-tenant
     reads/writes (see `identity` for executable sweeps).
   - Injection: SQL/NoSQL, command, template, header, log injection.
   - XSS and unsafe rendering of user content; CSRF on state changes.
   - Webhook forgery: unsigned, un-timestamped, replayable callbacks.
   - Secret exposure: keys in code, client bundles, logs, evidence,
     error messages; over-privileged API keys.
   - Upload abuse: type confusion, path traversal, stored payloads.
   - Rate limiting and abuse: credential stuffing, enumeration,
     resource exhaustion on expensive endpoints.
   - Dependency and supply chain: known CVEs, abandoned packages,
     typosquats, install scripts.
   - Data exposure: verbose errors, debug endpoints, backups and
     exports with weak access control.
3. **Verdict every candidate:** `confirmed` (reproduced or proven from
   code with the exact path), `needs-validation` (plausible, requires a
   runtime scenario to settle), or `rejected` (disproven — record the
   guard that kills it). No silent drops; the ledger shows its work.
4. **Prove confirmed findings safely.** Reproduce against the sandbox
   or local copy with synthetic accounts and data — never against real
   users' data, never with production credentials. Evidence is
   redacted before it is written.
5. **Close with scenarios.** Every confirmed finding becomes a
   permanent scenario bound to a security invariant, so the gate
   catches regression. P0/HIGH confirmed findings block shipping until
   the scenario passes on the fixed commit.

## Rules

- Defensive only: audit systems the user owns or is authorized to test.
  Findings are for fixing, with reproduction kept minimal and private.
- A scanner's output is a candidate list, not a verdict. Every scanner
  hit passes the disproof step before it blocks anything.
- "No findings" requires the coverage ledger: surfaces × classes
  checked, tools used, and blind spots named (no access, no staging,
  unscanned dependency tree).
- Rotating a leaked secret comes before investigating how it leaked.
  The rotation is verified, then the scenario is written.
