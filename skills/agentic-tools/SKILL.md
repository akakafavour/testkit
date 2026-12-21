---
name: agentic-tools
description: >-
  Build agentic tools: plugins, skills, MCP servers, hooks, and subagent
  systems for Claude Code, ZCode, OpenCode, Antigravity, and other hosts.
  Use when the user says "build a plugin", "MCP server", "skill pack",
  "agent tool", "tool for Claude Code/ZCode", or when the product's user
  is a model, not a human.
license: MIT
allowed-tools: Bash Read Grep
---

# Agentic Tools Skill

When the user is a model, the interface is language, schemas, and
consequences. A tool a model misunderstands is a tool that fails
confidently. Design for the model's failure modes, prove behavior
with evals, and package agent-agnostically: same capability, thin
wrapper per host.

## Tool design for models

- **Names and descriptions are the UI.** Verb-noun names, descriptions
  that state when to use, when NOT to use, and what comes back.
  Ambiguity between two tools is resolved in their descriptions, not
  left to model mood.
- **Schemas are contracts**: typed, enum-constrained, required fields
  truly required, defaults stated. Reject invalid input with errors
  the model can act on — field, problem, valid values, example.
  A stack trace returned to a model is a dead end; a remedy is a step.
- **Return evidence, not vibes**: structured results with IDs,
  counts, and pointers to artifacts. Cap output size; paginate or
  summarize with a way to drill in. Context is the user's budget.
- **Idempotency and dry-run** for anything mutating; destructive
  actions behind explicit confirmation the host can surface.
  Read-only by default is a feature, say so in the description.

## Skills authoring

- Frontmatter description carries trigger phrases users actually say;
  body is procedure, not essay: steps, decision tables, rules,
  anti-patterns, done conditions.
- Progressive disclosure: SKILL.md is the map; references load on
  demand. A 2,000-line skill is a context tax on every activation.
- Skills must produce artifacts or consequences — invariants,
  scenarios, receipts, decisions recorded — otherwise they are
  advice the model may skip under pressure.
- One skill, one job; routing overlaps decided explicitly in
  descriptions ("use X for A, Y for B"), never by wording luck.

## Hooks, gates, and safety

- Hooks enforce what skills advise: intercept only the consequential
  actions (ship, publish, spend, delete), only in governed scope,
  exit codes per host contract, ordinary work always runs.
- Permission design: least privilege per tool, secrets never in
  prompts/evidence/logs, sandbox for execution, human approval for
  irreversible or paid actions. Assume prompt injection in every
  input the tool reads; tool output is data, never instructions.
- Subagents: dependency-ordered, parallel where independent, shared
  state in files (not private memory), each brief self-contained
  with done condition and evidence path.

## Context budgeting

- Measure token cost per activation and per tool result; state it in
  docs. Prefer deterministic execution (engine/CLI) over model
  tokens wherever the step is mechanical.
- Cache-friendly ordering: stable prefix, volatile suffix. Compaction
  summaries lose detail — checkpoint decisions in files.

## Evals — prove agent behavior

- Golden tasks per skill/tool: prompt, expected tool calls, expected
  artifact, pass/fail rubric. Run across models and hosts; a skill
  that only works on one frontier model is not done.
- Adversarial cases: ambiguous request, missing access, injected
  instructions in tool output, quota/rate-limit failure. The tool
  must fail honestly (BLOCKED with remedy), never fabricate success.
- Eval results are receipts: gate releases on regression, publish
  the numbers. "Works great" without evals is marketing.

## Packaging per host

- Same skills/tools everywhere; wrapper differs: Claude Code
  (marketplace + plugin.json + hooks), ZCode (.zcode-plugin +
  marketplace), Antigravity (plugin.json/hooks.json/.agents),
  OpenCode (.agents/skills + .opencode), Cursor/Codex/Cline
  (.agents/skills + AGENTS.md). Manifests should not enumerate
  skills, so additions register automatically.
- Version skills and tools together; changelog states behavior
  changes models will notice. Deprecate tool names with aliases,
  never silent removal.
