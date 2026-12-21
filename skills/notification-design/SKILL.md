---
name: notification-design
description: >-
  Design push, email, SMS, and in-app notifications: permission priming, channel choice, frequency caps, quiet hours, digests, deep links, preference center, and measurement. Use when building notifications or fixing opt-out and spam. Triggers: push notification, email notification, SMS, permission prompt, frequency cap, quiet hours, digest, deep link, notification preferences, opt-out, unsubscribe.
---

# Notification Design

## Rule zero
A notification is an interruption with a cost. Every send must answer: **why
now, why this channel, why this user**. If any answer is "because we can", do
not send.

## Channel choice
| Channel | Use for | Never for |
|---|---|---|
| Push (iOS/Android/Web) | Time-sensitive, user-triggered, actionable | Marketing blasts, generic "we miss you" |
| Email | Receipts, digests, long-form, legal, re-engagement | Anything urgent |
| SMS | OTP, delivery, high-urgency security | Marketing without explicit opt-in |
| In-app | Contextual, non-urgent, next-step | Duplicating push |
| Banner | Page-level status, outage, maintenance | Transient success |

## Permission priming
- Prime before the OS/browser prompt: explain what the user will receive and why
  it is valuable.
- Ask at the moment of need (after the user does the action), not on first launch.
- Web push: browser prompt requires user gesture; iOS PWA push is limited.
- Android: define notification channels (Android 8+); users can mute per channel.
- Handle denial: explain what is lost, link to OS settings, never re-prompt in
  a loop.

## Notification taxonomy
- **Transactional:** receipt, shipping, password reset, security alert, OTP.
- **Engagement:** someone replied, task assigned, mentioned, milestone.
- **Marketing:** feature news, tips, upsell, re-engagement.
Each category has its own consent, frequency, and preference toggle.

## Frequency and timing
- Frequency cap per user per channel per day; quiet hours by timezone.
- Batch non-urgent into a digest (daily/weekly).
- Respect OS Do Not Disturb and app-level mute.
- No streak-guilt or fake urgency.

## Content rules
- One idea per notification. Specific, personal, actionable.
- Deep link to the exact screen/object, not the home page.
- Actions where supported (mark done, reply, snooze).
- Group related notifications (iOS/Android grouping) to avoid a wall of badges.
- Copy: who/what/why now. No "Don't miss out!".

## Preference center
- Categories, channels, frequency, unsubscribe, "pause all for 7 days".
- Unsubscribe one click; no login required for email unsubscribe.
- Consent log; region-aware (GDPR/CAN-SPAM/CASL).

## Measurement
Delivery rate, open/click, conversion, opt-out/unsubscribe, complaint rate,
notification-driven retention. A/B test timing and copy, not blast volume.

## Failure modes
- Asking for push permission on first launch.
- Duplicating push + email + in-app for the same event.
- Re-prompting after denial.
- Dark patterns: "Are you sure you want to miss out?".
- No preference center.

## Output
Notification plan: event → channel → timing → copy → deep link → preference
category → metric. Plus permission priming copy and denial-recovery copy.
