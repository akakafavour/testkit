---
name: micro-interactions
description: >-
  Design and implement motion with exact timing, easing, and interaction parameters from official and research data. Use for any animation, transition, hover, loading, toggle, modal, toast, scroll, or route change. Triggers: animation, transition, micro-interaction, hover, loading, modal, toast, scroll animation, View Transitions, reduced motion, INP.
---

# Micro-Interactions

## Four rules before any animation
1. **Motion serves meaning** — guide attention, confirm action, or tell a story.
   Decorative motion is debt.
2. **Animate only compositor properties:** `transform`, `opacity`, `filter`,
   `clip-path`. Never animate `width`, `height`, `top/left`, `margin`,
   `font-size`, `grid-template-*`.
3. **`prefers-reduced-motion` is mandatory** — reduce amplitude, not zero motion.
   Cross-fade instead of slide; disable parallax; cap velocity; disable autoplay.
   Do not set `animation-duration: 0.01ms` globally.
4. **Duration sweet zones:** micro-interaction 100–200ms · transition 150–400ms
   · page transition 300–500ms · feedback over 500ms feels laggy · exits ~20%
   faster than entrances.

## Button and press feedback
- Hover: `translateY(-1px)` + shadow increase, **150ms ease-out**.
- Press/active: `scale(0.97)` + shadow shrink, **80ms ease-out**.
- Hover+press+focus combinations must each show their own signal (shadow,
  scale, outline).
- Loader: ~1.2s cycle; reduced motion → opacity pulse.
- Checkbox: draw-on; support indeterminate state.
- Input validation: error shake; success check draw.

## Navigation and indicators
- Active indicator: pill/segment/underline with spring shared layout.
- Directionality: forward = new content slides from right; back = from left.
  Left-to-right slide reads calm; zoom and bottom-up read as positive surprise;
  hard cuts read as boredom.
- Quick switcher / global search: overlay fade in **150ms** + search box
  `scale(0.95→1)` spring.

## Layers and modals
- Tooltip: blur in/out, spring.
- Popover/dropdown: scale from the corner touching the trigger or slide from
  its side. Fade in **150ms ease-out**, grow **300ms spring**.
  Spring curve example: `linear(0, 0.45 15%, 1.08 35%, 0.97 55%, 1.01 75%, 1)`.
  Always declare a keyword easing fallback before `linear()`.
- Modal open: mask fade **200ms** + content `scale(0.95→1)` spring **300ms**.
- Modal close: content `scale(0.97)` + fade **200ms** + mask fade **150ms**.
- Drawer: spring side panel, blurred background, body scroll lock, Esc close.
- Focus management: trap inside on open, return to trigger on close.

## Lists, scroll, content reveal
- Enter viewport: fade in + `translateY(20px→0)`, **500ms ease-out**.
- List stagger: **30–80ms** per item; do not animate an entire section on scroll.
- Skeleton: shimmer ~1.2s cycle; cross-fade in when ready, skeleton blocks fade
  out at ~30ms intervals.
- Scroll-driven: native CSS `animation-timeline: view()`, end before full entry
  (`entry 0% cover 40%`). Never hijack scroll.
- Parallax speed table: background 0.2x · midground 0.5x · foreground/content
  1.0x · floating 1.2x. Max speed difference 20–30%; disable on touch.
- Scroll-to-bottom button: fade in on scroll up, 120ms, unread badge.

## Forms and selection
- Form submit: network timeout **>15s** before showing retry with preserved
  input; session expiry queues submission and re-authenticates.
- Toggle: 300ms ease; optional circular `clip-path` reveal 500ms from switch
  position. Server rejection: revert to previous state, inline error for **3s**.
- Pull-to-refresh: threshold **~60pt**, minimum spinner display **500ms**,
  `overscroll-behavior: contain`.
- Upload: 99% → slight pause + "Finalizing..."; 100% → fill, green, "Complete!";
  cancel → fade out, "Upload cancelled."
- Range slider: thumb sliding between snap steps, spring.
- Select/combobox: panel bounces open from trigger; Morph variant grows trigger
  into panel.

## Loading and status
- Optimistic UI: show success before confirmation.
- Success: color transition, icon animation, slight scale relax.
- Toast/snackbar: slide in **300ms**, out on dismiss **200ms**. Info/success →
  `role="status"` + `aria-live="polite"`; error → `role="alert"` +
  `aria-live="assertive"`. Errors persist until acknowledged.

## Page and route transitions
- Mobile native push/replace where available; web slide/fade 300–500ms.
- Shared element transitions only for **primary content the user is tracking**
  (hero image, heading). Remove temporary `view-transition-name` after the
  transition; do not transition elements with active animations.
- Cross-document (MPA): `@view-transition { navigation: auto; }` inside
  `prefers-reduced-motion: no-preference`; `types` + `pagereveal` for directional
  transitions; unsupported browsers get instant navigation.
- Scroll-driven CSS: `view-timeline` + `animation-timeline` + `animation-range`,
  declaration order matters (`animation-timeline` after `animation`), feature
  detect with `@supports ((animation-timeline: scroll()) and (animation-range: 0% 100%))`.

## Fluent timing table (Windows)
| Purpose | Easing | Timing |
|---|---|---|
| Direct entrance | `cubic-bezier(0,0,0,1)` | 167 / 250 / 333ms |
| Point-to-point | `cubic-bezier(0.55,0.55,0,1)` | 167 / 250 / 333ms |
| Direct exit | `cubic-bezier(0,0,0,1)` | 167ms + must combine fade out |
| Gentle exit | `cubic-bezier(1,0,1,1)` | 167ms |
| Bare minimum | linear | 83ms (opacity) |
| Strong entrance | elastic in, 3 keyframes | 167 / 167 / 333ms |

## Motion anti-patterns
- Never use bounce or elastic easing on UI feedback (dated, draws attention).
- Never animate layout properties casually — use transform, FLIP, grid.
- Feedback over 500ms feels laggy.
- Exits not faster than entrances.
- Animating everything — animation fatigue.
- Blocking interaction during animation unless intentional.
- Motion blur only for large, fast translations; keep brief; gate reduced motion.

## Performance (Web Vitals 2026)
- INP ≤ 200ms p75 · LCP ≤ 2.5s · CLS ≤ 0.10.
- New top INP killer: complex Framer Motion/Motion variants on click.
- `will-change` apply shortly before, remove after. `contain: layout style paint`
  to limit repaint range.
- Treat interaction as an SLO; segment mobile/desktop; ship behind flags;
  track p75 INP and rage-click rate.

## Audit toolchain
- MotionLint: deterministic checks (ease-in on UI, duration > 300ms, scale(0)
  entrance, transition: all, stagger outside 30–80ms, exits not faster).
- GitHub motion-audit per-frame findings: invisible-work, idle-frames,
  never-settles, pop-in/pop-out, appear-then-jump, overshoot, jiggle, stall,
  latency, hitch.
- INP attribution: input delay / processing duration / presentation delay;
  Long Animation Frames distinguishes style cost from layout cost.

## Boundary with illustration and immersive-media
For illustration-specific motion or hover morph, load `illustration`. For video
heroes, parallax, 3D/WebGL, or masking, load `immersive-media`. Timing/easing
values for those techniques are referenced from this skill — do not duplicate
them elsewhere.
