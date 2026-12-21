# TestKit in your agentic tool

TestKit is not an agent. Your agentic tool is the operator — it has the
browser, the MCP servers, and the orchestration. TestKit is the evidence
and gate layer it operates: invariants declared before code, deterministic
scenarios, tamper-evident receipts, and a ship gate.

Every host integration has the same two parts:

1. **The engine** — the `testkit` binary on your `PATH` (see the main
   README, "Installation"). Linux first, then Windows, then macOS.
2. **The plugin layer** — skills, agent personas, and hooks, installed
   the way your host expects.

Then, in each project you want governed: `testkit doctor` (measures the
machine and states safe limits — you never declare RAM/CPU), then
`testkit init`. The plugin also carries ten slash commands
(`testkit-build`, `testkit-design`, `testkit-adopt`, `testkit-verify`,
`testkit-review`, `testkit-security`, `testkit-predeploy`, `testkit-watch`,
`testkit-launch`, `testkit-ship`) and eighty skills — the same
eighty in every host; only the wrapper (hooks, commands,
workflow form) differs per host. They cover idea-to-launch conducting
and design (idea-to-launch, interview, archetypes, system-design,
architect), the core loop (adopt, verify, review, triage, replay,
ship-gate), shipping and running (deploy, operate, instrument, launch,
resilience, compound), and domain proof (security, money, identity,
web-quality, simplify, docs). See `workflows/README.md`
for each host's workflow form. Projects without
a `.testkit/` directory are never touched by the hooks.

Skill families: 23 core proof/conducting skills and 3 build-type
skills (`cli-tools`, `agentic-tools`, `agentic-ui`) carry full
frontmatter (license, allowed-tools). The 54 design/research skills
are verbatim imports from the author's design-studio pack — copied
byte-identical, name/description frontmatter only, not rewritten.
Hosts that require license/allowed-tools fields should treat the
imports as read-and-follow guidance under the repository MIT license.

## Claude Code

```text
/plugin marketplace add akakafavour/testkit
/plugin install testkit@testkit
```

The manifest lives at `.claude-plugin/plugin.json`; skills, agents, and
`hooks/hooks.json` are discovered at the plugin root, and `bin/` is added
to the Bash tool's PATH. Skills are namespaced, e.g. `/testkit:verify`.
The `PreToolUse` hook gates only ship commands (git commit/push/merge,
PR create/merge, publish, deploy) and only in governed projects;
ordinary commands — including the ones that fix a failure — always run.

## ZCode

ZCode reads `.zcode-plugin/plugin.json` (falling back to the Claude Code
manifest) and includes the Claude Code marketplace by default, so the
same plugin installs from **Plugin Marketplace → Personal**, or add this
repository as your own marketplace (`akakafavour/testkit`) and install
**testkit** from it. Skills, subagents, and hooks register together;
disabling the plugin disables them together.

## Antigravity

The plugin root `plugin.json` + `hooks.json` + `skills/` + `agents/`
layout is the Antigravity plugin form. Place this repository (or a
release copy of it) in `.agents/plugins/testkit/` in your workspace, or
install it through the Antigravity plugin manager. Workspace skills also
work standalone from `.agents/skills/`, and the workflow files copy to
`.agents/workflows/` as slash commands.

## OpenCode

OpenCode reads skills natively, including the shared locations. From a
clone of this repository, copy the skills into your project:

```sh
mkdir -p .agents/skills .opencode/agents
cp -r /path/to/testkit/skills/* .agents/skills/
cp /path/to/testkit/agents/*.md .opencode/agents/
mkdir -p .opencode/commands && cp /path/to/testkit/commands/*.md .opencode/commands/
```

Add one line to your project's `AGENTS.md`: "This repository is
TestKit-governed; read `TESTKIT.md` and do not ship until
`testkit gate` passes." For enforcement, enable the git hook below —
OpenCode plugins are code, and TestKit deliberately ships no
host-specific code beyond the engine.

## Cursor, Codex, Cline, Gemini CLI, and other SKILL.md hosts

Same recipe as OpenCode: copy `skills/*` into `.agents/skills/` (or your
host's native skills directory), copy `agents/*.md` where your host
reads subagents, and point `AGENTS.md` at `TESTKIT.md`.

## Enforcement without host hooks (any tool, any OS)

```sh
cp -r /path/to/testkit/.githooks .githooks
git config core.hooksPath .githooks
```

The pre-commit hook runs `testkit hook pre-commit`: it blocks the commit
when the gate is blocked in a governed project and does nothing anywhere
else. CI should run `testkit gate` the same way.

## What the hooks will and will not do

- Ship commands are gated; everything else always runs.
- Ungoverned projects (no `.testkit/`) are never blocked.
- The session-end hook only warns; it never traps a session.
- No receipt means not proven: an empty ledger blocks the gate.
- A human release owner may override in writing; an override never
  turns a failure into a pass, and receipts are never edited.
