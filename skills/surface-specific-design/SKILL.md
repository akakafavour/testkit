---
name: surface-specific-design
description: >-
  Design for wearables, automotive HMI, TV/large screens, chatbots, workflow builders, kiosks, and spatial interfaces. Use when the surface is not a normal web or phone screen. Triggers: smartwatch, watchOS, Wear OS, car UI, automotive, TV, large screen, chatbot, agent UI, workflow builder, kiosk, AR, voice.
---

# Surface-Specific Design

Load only the reference file for the current surface.

| Surface | Core constraint | Non-negotiable |
|---|---|---|
| Wearable | Glanceable, seconds not minutes | Black background, one action, large margins |
| Automotive | Safety-critical, divided attention | One-hand operation, voice, visual/audio/tactile confirmation |
| TV / large screen | 10-foot UI, focus navigation | D-pad focus, no hover, safe margins |
| Chatbot / agent UI | Conversation-first | Progressive complexity, max 2 actions per card, latency transparency |
| Workflow builder | Delegated agency | Checkpoints, approval gates, inspectability, rollback |
| Kiosk | Touch, no keyboard, short sessions | One task, big targets, timeout recovery |
| Spatial / voice | Comfort and ambiguity | No hidden gestures, confirm destructive voice actions |

## Rules
- Do not shrink a phone UI. Recompose for the surface.
- Safety-critical surfaces require confirmation and never deep navigation.
- Agentic surfaces must show what the agent is doing, why, and how to stop it.

## Specific constraints to encode

- **Wear OS:** circular screens have roughly 22% less usable space than square screens and need larger margins; design on black to visually extend the bezel.
- **Automotive:** controls should be operable with one hand, provide visual/auditory/tactile confirmation, and include a dedicated voice-control button.
- **Chatbot/agent UI:** conversation-first, progressive complexity, limited to two actions per card, no deep configuration inside the chat.
- **Workflow/agentic UI:** checkpoints, permissions, approval steps, pause/resume, rollback, logs, and inspectable evidence are now standard patterns.

## Surface boundary
Phones and tablets are handled by `mobile-platform-patterns` and
`responsive-prototyping`. This skill is for non-standard surfaces: wearable,
automotive, TV/large screen, chatbot/agent UI, workflow builder, kiosk, spatial.

## Boundary with conversational-ui
Chatbot/agent surface rules here are high-level. Dialog state machines, voice,
TTS/STT, intent/fallback, prompt-injection safety live in `conversational-ui`.
