---
name: ux-writing
description: >-
  Define product voice and tone, then apply it to labels, navigation, onboarding, notifications, and system messaging. Use for tone-of-voice guidelines and any product-wide wording system. Triggers: voice and tone, tone of voice, product language, labels, navigation naming, notification copy, "what should the product call this".
---

# UX Writing

## The voice vs tone split
- **Voice** is constant: three adjectives, three anti-adjectives, one sample
  paragraph in voice and one in anti-voice.
- **Tone** flexes by context: calm in errors, warm in onboarding, crisp in
  billing, careful in destructive actions.

## The 4 dimensions of product tone
1. **Formality** — casual ↔ formal
2. **Emotion** — playful ↔ serious
3. **Certainty** — hedged ↔ confident
4. **Energy** — calm ↔ urgent

State the default position for each, and where it changes (error = calm and
certain; celebration = warm and brief).

## Naming system (labels and navigation)
- **One name per concept.** Never drift between "workspace / project / board".
- **Noun-based navigation**, verb-based actions, adjective-based states.
- **No internal jargon** in customer-facing labels.
- Match the user's mental model, not the org chart (feeds `information-architecture`).

## Message patterns
- **Error:** what happened · why (when useful) · how to fix. Calm, factual, no blame.
- **Empty state:** what would be here · how to start · one action.
- **Confirmation:** state the consequence, then the button. Never "Are you sure?".
- **Notification:** one line, one action, no urgency unless real.
- **Onboarding:** one job per screen; show value by letting them do the real thing.
- **Loading / progress:** what is happening, how long, what they can do meanwhile.

## Banned
- "Oops!", "Uh oh!", "Something went wrong" with no fix
- "Supercharge", "seamlessly", "build the future of"
- "Click here", "Submit", "OK" as primary buttons
- Emoji as status icons
- Blaming the user for an error the system caused

## Consistency check
Any new string must be tested against the voice sheet and the naming list.
Flag drift.

## Output
A voice sheet + naming list + message pattern bank, so the team writes
consistently without asking each time.

## Failure modes
- Voice described as "friendly and professional".
- Different names for the same object across screens.
- Tone that flips to cheerful during errors.
