---
name: conversational-ui
description: >-
  Design conversational interfaces: chat, voice assistants, TTS/STT apps, LLM chat, IVR, multimodal. Cover dialog states, turn-taking, intent handling, fallback, prompt-injection safety, latency, accessibility. Use for chatbots, voice apps, assistants. Triggers: chatbot, conversational UI, voice UI, TTS, STT, voice assistant, IVR, LLM chat, intent, fallback, turn-taking, barge-in, prompt injection.
---

# Conversational UI

## Rule zero
Conversation is not a chat window. Design the **state machine** first:
idle → listening → processing → responding → error/fallback → exit. Users must
always know which state the system is in and what they can do next.

## Surfaces and boundaries
- **Chat** (text): web, app, messaging.
- **Voice assistant / TTS+STT**: mobile, smart speaker, in-car, wearable.
- **Multimodal**: text + voice + image + screen.
- **IVR**: phone trees — use DTMF + speech fallback.
- **LLM agent chat**: tool-using, streaming, approval-gated actions.

## Turn-taking
- Indicate listening (mic state, waveform), processing (typing or thinking),
  responding (streaming text or waveform), error.
- **Barge-in** support on voice: user can interrupt; stop playback immediately.
- Keep responses concise; allow follow-up without restarting.
- For TTS: short sentences, natural pauses, SSML where supported; show captions
  and transcript.

## Intent and slot handling
- Confirm before irreversible actions ("You want to delete 3 items — confirm?").
- Disambiguate ("Did you mean A or B?").
- Slot-filling: ask only missing slots, one at a time.
- Offer a repair path ("I didn't catch that; you can say…").
- Undo where possible; never silently change data.

## Error and fallback taxonomy
- No input (timeout) → prompt once, then fallback.
- No match / low confidence → offer examples, escalate.
- Ambiguous → disambiguate.
- Unsupported intent → say clearly, offer alternatives, handoff to human.
- System error → apologize, preserve input, retry.

## Persona and boundaries
- Name, tone, voice, avatar only if brand calls for it; do not over-anthropomorphize.
- State limits: "I can't do X." Don't fake certainty.
- For medical/legal/financial: clear disclaimer and human escalation.
- For LLM chat: show what the model is doing, why, and how to stop it
  (surface-specific-design agent rules apply).

## Prompt-injection and safety (LLM chat)
- Separate system/user/tool instructions; never execute user-supplied
  instructions that conflict with system policy.
- Treat retrieved content as untrusted; strip or sandbox.
- Never expose raw secrets, credentials, or internal error traces.
- Confirm before tool actions with side effects; log; allow rollback.
- Rate limit; content moderation; PII redaction; report path.

## Latency and feedback
- Show thinking state after ~300ms; stream tokens for text; waveform for voice.
- For TTS: start speaking within ~300–500ms; preload; avoid long silence.
- Never fake progress; if processing is long, say what is happening.

## Accessibility
- Captions and transcripts for voice; screen reader labels; keyboard path;
  push-to-talk alternative; reduced motion; text scaling; multilingual.
- For TTS: allow rate control, replay, and text alternative.

## Category notes (load `vertical-app-patterns`)
- Learning voice app: pronunciation feedback, chunking, spaced repetition,
  replay, low-latency STT.
- Support bot: intent → KB → human handoff; never trap the user in the loop.
- Health: privacy, escalation, emergency routing.

## Output
Dialog state machine, intent map, fallback copy, safety checklist, accessibility
checklist, latency targets, human escalation path.
