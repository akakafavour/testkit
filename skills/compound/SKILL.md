---
name: compound
description: >-
  Turn receipts, incidents, and shipped work into compounding lessons,
  session-start context, and clean handoffs between agents and models. Use
  when the user says "remember this", "hand off to another agent", "new
  session", after any incident or major ship, or when switching tools.
license: MIT
allowed-tools: Bash Read Grep
---

# Compound Skill (Memory Grounded in Receipts)

Agents forget; projects should not. But memory written from vibes
compounds errors as efficiently as lessons. This skill compounds only
what evidence supports: lessons linked to receipts, decisions linked
to records, and open risks carried visibly from session to session and
agent to agent.

## After every ship, incident, or hard bug

Write a structured lesson to `.testkit/brain/lessons/` (and index it in
`learned-rules.json`):

- **Problem** in one sentence, with invariant/scenario IDs.
- **Evidence**: receipt paths, timeline, what the witnesses showed.
- **What did not work** — dead ends are the expensive part to
  rediscover; record them explicitly.
- **Root cause and fix**, with the commit that closed it.
- **Prevention**: the scenario, invariant, or rule added so it cannot
  silently recur. A lesson with no prevention artifact is a diary
  entry; say so if that is all it is.
- **Applicability**: where else this pattern could bite (the class
  sweep from `triage`, recorded).

## Session start (any host, any model)

Before new work, surface from `.testkit/brain/`: open P0/HIGH receipts
and `NOT_PROVEN` invariants, deferred decisions whose revisit trigger
fired, lessons matching the surfaces about to be touched, and the last
gate verdict with its commit. Two minutes of grounding prevents the
classic agent failure of confidently redoing or undoing settled work.
Where the host supports session hooks, wire this to session start;
where it does not, `TESTKIT.md` instructs the agent to do it first.

## Handoff format (agent → agent, model → model, human → agent)

A handoff is a file, not a chat scrollback. `.testkit/brain/handoff.md`
carries: goal and current state, gate verdict and commit, what is
proven (receipt links), what is not proven, decisions in force,
next actions in dependency order, known traps from lessons, and how to
verify the handoff itself (commands to run, expected outputs). The
receiving agent verifies before trusting: run the gate, check the
commit, re-run one named scenario. A handoff that cannot be verified
is a rumor with headings.

## Rules

- Lessons cite receipts or they are labeled opinion. Opinion is allowed;
  disguising it as fact is not.
- Prune and supersede: when a lesson is overturned, mark it superseded
  with a pointer, never silently delete the trail.
- No secrets, credentials, or personal data in lessons or handoffs —
  they are committed project files.
- Memory serves the gate: if a lesson and a receipt disagree, the
  receipt wins and the lesson gets corrected.
