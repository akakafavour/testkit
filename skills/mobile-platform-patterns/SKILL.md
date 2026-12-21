---
name: mobile-platform-patterns
description: >-
  Design for iOS, Android, and PWA: platform conventions, safe areas, navigation, gestures, sheets, keyboards, permissions, lifecycle, deep links, tablet/adaptive, offline, app icon/splash/update prompts. Use for native or mobile web interfaces. Triggers: iOS, Android, PWA, mobile app, safe area, bottom sheet, gesture, permission prompt, deep link, tablet, app icon, splash screen, offline.
---

# Mobile Platform Patterns

## Rule zero
Do not shrink a desktop UI. Do not put iOS patterns on Android or vice versa.
Follow platform convention unless there is a strong reason.

## Platform conventions
iOS: back swipe from edge; tab bar bottom; large titles; action sheets; share
sheet; native pickers; safe area for notch/Dynamic Island/home indicator.

Android: system back button/gesture; bottom navigation or rail; Material
components; snackbars; bottom sheets; ripple; respect system bars/cutouts;
edge-to-edge carefully.

Web/PWA: manifest, service worker, offline page, install prompt, home screen
icon, splash. iOS PWA limits: push limited, no vibration API, storage eviction,
Web Share API only. Back button and URL state.

## Navigation
- Primary nav: tab bar/bottom nav 3–5 items; drawer for secondary; avoid
  hamburger for primary tasks.
- Stack push/pop; preserve scroll/state; restore on return.
- Deep links open right screen with back stack.
- Modal for focused task; push for hierarchy. No nested tabs; don't hide
  primary actions behind gestures.

## Overlays
- Action sheet for choices; modal for blocking focused task; bottom sheet for
  contextual details/actions; full-screen for complex flow.
- Dismiss gestures; keyboard avoidance; focus management; no stacking modals;
  safe areas; scroll lock.

## Keyboard and input
- Correct input types; return key label (next/go/search); focus next; scroll to
  focused field.
- Avoid fixed bottom CTA hidden by keyboard; adjust safe area.
- Hide keyboard on scroll; allow dismissal.

## Permissions
- Prime before OS prompt; ask at moment of need; explain benefit.
- Denial: explain lost function, link to settings.
- Notifications after value; never on first launch.
- Camera/mic/location/photos only when used.

## Lifecycle and states
Background/foreground resume; interrupted by call; network change; low battery;
offline; update. Save drafts and state; resume. Offline: cached content, queued
actions, clear indicator, retry.

## Gestures
Swipe, long-press, pinch, drag; provide discoverability and alternative
(button/menu). Avoid conflicts with system back/scroll; no destructive gesture
without confirmation/undo. Haptics as enhancement, not sole feedback.

## Adaptive and tablet
Compact/regular widths; split view; orientation; foldables. Don't stretch phone
UI; use sidebars/rails. Safe areas for rounded corners.

## App lifecycle UI
App icon, splash/launch, update prompt (soft vs forced), what's new. Force update
only for security/breaking; explain.

## Accessibility
VoiceOver/TalkBack labels, traits, focus order, dynamic type, reduced motion,
target sizes, contrast, captions. Test keyboard (iPad) and screen readers.

## Output
Per-screen spec: platform, navigation, safe area, gesture, permission, keyboard,
states, offline, accessibility.
