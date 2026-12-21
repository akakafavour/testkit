---
name: agentic-ui
description: >-
  Design agentic UIs: chat plus structured workspace, streaming tool calls,
  approval sheets, generative UI, artifacts/canvas, agent state visibility.
  Use when the user says "AI app UI", "chat interface", "agent dashboard",
  "copilot UI", "agentic UI framework", or when the product is an agent
  users watch, steer, and approve.
license: MIT
allowed-tools: Bash Read Grep
---

# Agentic UI Skill

An agentic UI is not a chat box with a spinner. It is a control room
for a probabilistic worker: users must see what the agent is doing,
trust what it claims, interrupt it, and approve what matters —
without reading a transcript like a log file.

## The shape: conversation + workspace

- **Chat is the steering wheel, not the whole car.** Pair the
  conversation with structured surfaces: task list, artifacts/canvas
  panel, files, approvals queue, history with search. Long outputs
  become artifacts users can open, edit, and share — not chat scroll.
- Sidebar hierarchy: search first, new task, library/plugins,
  workspaces, recent items, account/settings last. Chat history gets
  a dedicated page (search/filter/sort/rename/delete), scoped per
  workspace; isolation between clients/workspaces is visible in UI.
- Right panel renders multiple things in tabs (artifact, diff,
  browser, evidence); mobile collapses to bottom sheets for
  permission/question/approval — never desktop modals shrunk.

## Making agent work visible

- **State, always legible**: thinking / working (which tool, on
  what) / waiting-for-approval / blocked (why, what unblocks) /
  done (with evidence). A spinner with no state is a trust leak.
- Tool calls render as compact, expandable cards: name, target,
  result summary, duration. Raw JSON behind a toggle, never default.
- Streaming text with stable layout (no jumping), code/diff
  highlighting as it arrives, and a stop button that actually stops
  — plus steer/queue: type while it works, messages apply at the
  next step boundary, shown as queued.
- Claims carry evidence links: receipts, sources, files changed
  (+n/−n), tests run. "Done" without evidence is styled as a claim,
  not a fact.

## Approvals and trust calibration

- Approval cards state action, target, cost/risk, and reversibility
  in plain language; approve / edit / decline / always-allow (scoped,
  never for publish/send/spend/delete). Batch approvals list every
  item — no approve-all over unseen actions.
- Permissions are sheets with memory: what was allowed, where, how
  to revoke. Quiet hours and notification preferences enforced, not
  decorative.
- Trust is calibrated by honesty UI: confidence where meaningful,
  "not checked" lists, error states with remedy and retry, rate-
  limit/quota states that say when and what to do — never silent
  failure or fake progress.

## Generative UI

- Agent-generated components come from a constrained component
  library with typed props — never raw HTML from the model.
  Forms, tables, charts, and pickers as structured widgets with
  real validation; user answers return as data, not parsed prose.
- Every generated surface has loading, empty, and error states;
  accessibility is not optional (below).

## Framework choice, neutrally

- Chat-first SDKs (Vercel AI SDK, assistant-ui class): fastest to a
  streaming chat with tool rendering; you build workspace/approvals.
- Agent-framework UIs (CopilotKit, LangGraph Studio class): state
  sync and human-in-the-loop built in; opinionated about backend.
- Custom (React/Next + websockets/SSE): full control of workspace,
  panels, and isolation; you own streaming, reconnection, and state.
  Choose by how much structured workspace the product needs — the
  more it is a control room, the more custom pays off. Record the
  choice as an ADR with the tradeoff named.

## Accessibility and proof

- Streaming content uses polite live regions, not assertive spam;
  focus management on approval sheets; full keyboard path for
  approve/decline/stop; contrast and reduced-motion honored;
  tool cards readable by screen readers as summaries.
- Scenarios prove it: agent flow with approval granted/denied,
  interrupt mid-tool-call, blocked state with remedy, artifact
  rendering, workspace isolation. Browser evidence via `agent`
  scenarios; a11y budgets via web-quality.
