---
name: identity
description: >-
  Auth and tenancy proof — sessions, password reset, OAuth, role matrix,
  tenant isolation sweeps as executable scenarios. Use when the user says
  "add login", "user accounts", "multi-tenant", "roles and permissions",
  "can users see each other's data", or before onboarding real users.
license: MIT
allowed-tools: Bash Read Grep
---

# Identity Skill (Auth & Tenancy Proof)

"Users can only see their own data" is the most-claimed and
least-proven sentence in vibecoded software. This skill turns identity
claims into executable sweeps: synthetic accounts attack the app's
boundaries in the sandbox or locally, and the receipts — not the code
reading — say whether isolation holds.

## Declare the identity model first

In `.testkit/brain/architecture.md`, before scenarios: account types,
role matrix (who may do what to which resources), tenancy model
(user-owned, workspace-owned, shared), session lifetime and revocation
rules, password/reset policy, OAuth providers, and what happens on
account deletion. Every cell of the role matrix is a candidate
invariant; ambiguous cells are interview questions, not defaults.

## Scenario sweeps (synthetic accounts only)

1. **Tenant isolation sweep.** Create tenant A and tenant B with data.
   As B, attempt read/write/delete on every A resource by ID — direct
   URLs, API calls, exports, search, file downloads, websocket/queue
   channels. Every attempt must fail closed (404/403, no data in error
   bodies). New endpoints join the sweep automatically via `testkit
   map`; an endpoint not in the sweep is `NOT_PROVEN`, named as such.
2. **Role matrix sweep.** For each role × action cell declared
   forbidden, attempt it. Privilege escalation paths get special
   attention: self-promotion via profile update, mass assignment,
   invite flows, API keys with broader scope than their owner.
3. **Session lifecycle.** Login, logout (token actually dead after),
   expiry, concurrent sessions per policy, session fixation, cookie
   flags (HttpOnly, Secure, SameSite), token storage on clients.
4. **Password reset.** Token single-use, expiry, enumeration resistance
   (same response for known/unknown emails), reset invalidates other
   sessions per policy, no token leakage in logs or referrers.
5. **OAuth and social login.** State/PKCE enforced, account linking
   cannot hijack an existing account by email collision, provider
   disconnect behaves as declared.
6. **Abuse controls.** Login throttling/lockout, credential-stuffing
   resistance, signup enumeration, invite spam limits.
7. **Deletion and export.** Account deletion actually deletes or
   anonymizes per policy (including backups' stated window); data
   export contains the user's data and nobody else's.

## Database-layer checks

Where the platform supports it (e.g. Postgres row-level security via
Supabase), isolation is proven at the database layer too, not only in
app code: query as tenant B with app checks bypassed and confirm the
database itself refuses. App-only checks with an open database are a
HIGH finding waiting for its first direct-API caller.

## Rules

- Synthetic accounts and data only; never test against real users'
  records, and credentials for test accounts stay out of evidence.
- Any cross-tenant success is P0, blocks the gate, and triggers a
  class sweep (see `triage`): one IDOR means audit every endpoint.
- Auth changes re-run the full sweep, not the touched corner. Identity
  regressions hide in refactors.
- "We use the framework's auth" is a starting point, not a verdict:
  the sweep proves the configuration, which is where auth fails.
