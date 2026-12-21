---
name: architect
description: >-
  Lead Day-0 system design and planning for any application. Use when the user says
  "plan my app", "design the architecture", "choose tech stack", "set up data model",
  or "create system design". Gathers requirements, selects technology stack, models
  schemas and API contracts, and defines the independent invariants that serve as
  TestKit's verification oracle.
license: MIT
allowed-tools: Read Grep Bash
---

# Architect Skill (Day-0 Foundation)

This skill guides the builder from raw human intent to a complete, production-ready system blueprint.

**Required inputs first:** the `interview` record (settled decisions,
users, core flows), the `archetypes` selection (app type and its
never-break list), and the `system-design` output (scale envelope,
component map, data/index design, deployment mechanism, failure
modes, ADRs with candidate invariants) in `.testkit/brain/`. If any
is missing, run those skills first — invariants declared without
them are guesses. The `idea-to-launch` conductor sequences this.

## Workflow

1. **Requirements & Scope (from interview + archetype + system design):**
   - Confirm target users, core workflows, platform limits, and non-functional requirements against the interview record; resolve contradictions with the user, do not silently pick.
   - Carry the archetype's never-break list and system design's candidate invariants into step 4.

2. **Stack Selection:**
   - Choose runtime, backend framework, database, and infrastructure based on project profile and scale.
   - Respect user constraints ("analyse the decision made, never argue without measurement").

3. **Data Model, Contracts & Algorithmic Design:**
   - Define database tables, relations, and index types (B-Tree, Hash, GIN).
   - Evaluate algorithmic complexity upfront: enforce $O(\log N)$ or $O(1)$ lookups on hot paths (Prefix Tries for search, Min-Heaps for ranking, Inverted Indexes).
   - Define API contracts and role authorization matrix (Admin, User, Guest, Anonymous).

4. **Declare Invariants; Measure Envelopes — Never Ask the User to Size Hardware:**
   - Declare independent invariants *before* code is written.
   - The user does not decide RAM, CPU, or storage numbers. Run
     `testkit doctor`: the engine measures the machine it is on (low-end
     laptop, mid-range, high-end) and derives safe limits so local
     verification never overloads or overheats the host. In TestKit
     Cloud mode the sandbox size is chosen for the user; no sizing
     decision reaches them either way.
   - Separate three budgets: host safety (measured, automatic), the
     target envelope (what the deployed app may consume on its VPS/PaaS
     plan — inferred from the chosen platform, proposed by you, approved
     by the human only when it is a cost decision), and the load target
     (virtual users, ramped gradually with abort thresholds).
   - Heavy proof runs in the TestKit Cloud sandbox by default —
     never by cooking the user's laptop. Local mode is the
     privacy/offline option; `--heavy` exists only as an explicit
     local opt-in. There is no VPS, CI, or preview test mode;
     those are deploy targets and operate-mode evidence sources.
   - Record invariants and chosen target envelopes in `.testkit/brain/architecture.md`.

5. **Authority & Negative Constraints:**
   - **Supreme Source of Truth:** `.testkit/brain/architecture.md` is the immutable authority. Any coding agent that introduces unapproved frameworks, schema drift, or conflicting contracts is flagged for an invariant breach.
   - **Do NOT Invent Mock Stubs:** Never create fictitious data schemas or invent mock responses when a real schema or API contract has been declared.

6. **Handover to Coding Agent:**
   - Package the plan, architecture, and invariants so the coding agent can implement features directly to specification.
