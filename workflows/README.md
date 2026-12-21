# TestKit workflows, per host

Every agentic tool has its own version of a workflow. TestKit ships the
same ten procedures in each host's native form, all driving the same
skills, agents, hooks, and engine — so the proof standard does not change
when you switch tools.

| Procedure | Purpose |
| --- | --- |
| `testkit-build` | Idea to launch: conduct the full product build |
| `testkit-design` | System design before code (archetype, envelope, ADRs) |
| `testkit-adopt` | Bring an existing project under governance |
| `testkit-verify` | Verify invariants, gather evidence, gate |
| `testkit-review` | Adversarial fresh-context diff review |
| `testkit-security` | Coverage-ledger security audit |
| `testkit-predeploy` | Pre-deployment phase in the cloud sandbox (or locally), then deploy |
| `testkit-watch` | Watch production, correlate platform evidence |
| `testkit-launch` | Pre-launch readiness with verdicts |
| `testkit-ship` | Ship only through a green gate |

## Claude Code

- Plugin `commands/` become slash commands (`/testkit:testkit-verify`
  style namespacing applies), skills and agents register from the plugin,
  and hooks gate ship commands.
- Dynamic workflows: copy `workflows/claude/testkit-verify.js` to
  `.claude/workflows/` in a governed project to run verification as a
  scripted subagent orchestration (`/testkit-verify`, monitor with
  `/workflows`). The workflow gathers evidence in parallel; the engine
  and gate still decide.

## ZCode

- Plugin `commands/` are ZCode commands (also readable from
  `.zcode/commands/` or `.agents/commands/` in a workspace), subagents
  dispatch in parallel with status cards, skills load on demand, and
  hooks run on lifecycle events with JSON on stdin. A "workflow" in
  ZCode is a command that sequences subagents + skills + hooks — exactly
  what the ten command files do.

## OpenCode

- Copy `commands/*.md` to `.opencode/commands/`, skills to
  `.agents/skills/`, agents to `.opencode/agents/`. Commands support
  `$ARGUMENTS` and shell-output injection; enforcement comes from the
  git pre-commit hook and CI gate.

## Antigravity

- Copy `workflows/*.md` to `.agents/workflows/` in the workspace; each
  file's `description` frontmatter registers it as a slash command.
  Skills live in `.agents/skills/`, and the plugin form (root
  `plugin.json` + `hooks.json`) carries the gate hooks.

## Cursor, Codex, Cline, Gemini CLI, others

- Skills in `.agents/skills/` (or the host's native skills directory),
  the workflow markdown as rules/commands where supported, `AGENTS.md`
  pointing at `TESTKIT.md`, and the git/CI gate for enforcement. The
  engine does not care which host produced the evidence.
