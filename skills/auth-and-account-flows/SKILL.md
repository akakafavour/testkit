---
name: auth-and-account-flows
description: >-
  Design sign up, login, password reset, magic link, passkey, OAuth, 2FA, session expiry, account deletion, consent and privacy UI. Use for authentication and account management screens. Triggers: sign up, login, password reset, magic link, passkey, WebAuthn, OAuth, SSO, 2FA, session expired, account deletion, consent, cookie banner, privacy settings.
---

# Auth & Account Flows

## Rule zero
Authentication is a barrier to value. Minimize friction, preserve work, and never
lose user input. Security UX should be clear, not theatrical.

## Sign up and login
- Prefer passkeys/WebAuthn, magic link, or OAuth where appropriate; support
  passwordless.
- Offer expected methods: email, Google/Apple/Microsoft, SSO for enterprise.
- One email field first; progressive disclosure for password/additional fields.
- Correct `autocomplete`: `email`, `current-password`, `new-password`,
  `one-time-code`.
- Allow paste; show/hide password; no arbitrary complexity rules; strength
  feedback and breach checks where possible.
- Do not require password confirmation unless research shows it reduces errors.
- Clear labels; inline errors; preserve email on failure; never clear the form.
- Rate limit and lockout messaging that helps legitimate users.
- Account enumeration: follow security policy on "email not found" messages.

## Password reset
- One email field; clear confirmation; don't reveal account existence if policy
  requires.
- Expiring link; clear expiry and resend; preserve new-password state; after
  reset, log in and return to previous destination if safe.
- Support passkey recovery and backup codes.

## 2FA and recovery
- Support TOTP, passkeys, security keys, recovery codes; remember-device option.
- OTP input: `inputmode="numeric"`, `autocomplete="one-time-code"`, paste
  allowed, careful auto-advance.
- Clear fallback path; never lock out without recovery.
- Show active sessions/devices; allow revoke.

## Session expiry
- Warn before expiry if user has unsaved work.
- Preserve draft; re-authenticate and return to the same state.
- Never silently log out and lose data.

## Account deletion and data
- State consequences clearly; offer export; confirmation (type-to-confirm only
  for high risk).
- Grace period if applicable; explain what is deleted and when.
- Accessible, not hidden behind dark patterns.

## Consent and privacy UI
- Cookie/tracking banner: reject as easy as accept; granular categories; no
  pre-ticked; remember choice; region-aware; link to policy.
- Consent preferences accessible later; data export/deletion requests.
- No dark patterns (nagging, confusing buttons, hidden reject).
- Legal text belongs in `legal-pages`; consent UI belongs here /
  `interaction-patterns`.

## SSO / enterprise
- Domain capture; SAML/OIDC; just-in-time provisioning; role mapping; clear
  error states; admin invite flows; seat management.

## Accessibility
Labels, autocomplete, error association, focus management, announcements,
keyboard-only completion, focus visible, accessible CAPTCHA alternative.
Mobile: biometric unlock, passkeys, autofill, input types.

## Output
Flow map for sign up, login, reset, 2FA, session expiry, deletion, consent;
fields and attributes; error/loading/success states; security and accessibility
notes.
