---
name: screen-mapper
description: >-
  Map every screen an app or product needs, including unplanned ones: 404, empty states, errors, loading, onboarding, settings. Use when starting an app idea or when a flow feels incomplete. Triggers: "what screens do I need", "map the app", "screen list", 404, empty state, "what am I missing".
---

# Screen Mapper

## Rule
For every feature, there are **at least five screens**, not one:
**happy path, empty, loading, error, success.** Most designers only draw the happy path.

## The mandatory screen inventory

**Access & identity:** sign up, log in, forgot password, verify email, reset password, onboarding (first-run), permission requests.

**Core flows:** for every primary task — the happy path, plus empty, loading, error, success, and confirmation.

**Recovery & edge:** 404, 403, 500, offline, session expired, payment failed, no results, search empty, filter empty.

**Account & settings:** profile, preferences, notifications, billing, security, delete account, logout.

**System states:** loading skeleton, indeterminate progress, toast, modal, bottom sheet, confirmation dialog, destructive confirmation.

**Content states:** first-run empty ("nothing here yet"), user-cleared empty, no-results empty.

## Output format
A table with columns: **Screen | Trigger | Primary action | Empty/loading/error variant | Priority (P0/P1/P2).**

## Rules
- P0 = required for launch. P1 = required within 30 days. P2 = nice to have.
- Every destructive screen gets a confirmation state.
- Every list gets an empty state and a loading state.
- Every form gets an inline error state and a success state.
- Do not invent screens the product does not need. Map only what the flows require.

## Additional mandatory flow screens
- Onboarding/activation: welcome, setup, permission priming, permission denied,
  skipped/resumed, success.
- Auth: sign up, login, reset, verification, 2FA, session expired, account
  deletion.
- Consent: cookie/tracking banner, privacy preferences.
- Notifications: permission priming, preferences, notification center.
- Commerce (if applicable): cart, checkout, payment, address, confirmation,
  payment failed.
- Offline, network error, update required, maintenance.
