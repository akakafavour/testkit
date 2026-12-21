# TestKit beta

TestKit is in beta. The promise being tested is narrow and exact:

> Your agentic tool (Claude Code, ZCode, OpenCode, Antigravity, …) is the
> operator. TestKit is the evidence and gate layer it operates:
> invariants declared before code, deterministic scenarios, tamper-evident
> receipts, and a ship gate that blocks when proof is missing or failing.
> Nothing more, nothing less.

## What beta testers should try

1. Install the engine and the plugin for your host (README →
   "Installation", then `adapters/README.md`). Linux first, then
   Windows, then macOS.
2. Run `testkit doctor` (measured host profile and safe limits), then
   `testkit init` in a real project — new or existing (`adopt` skill). Have the Architect declare
   invariants in `.testkit/brain/architecture.md` before new code.
3. Add scenarios for money, permissions, schedules, and the flows you
   would be embarrassed to break. Use `agent` scenarios for browser/UI
   flows: your host agent drives its browser/MCP tools and writes the
   evidence; TestKit notarizes it.
4. Try to ship with a failing or missing receipt. The gate — and the
   host hook on commit/push/PR/deploy — should stop you, while ordinary
   commands keep working.
5. Break something on purpose, watch the receipt fail, fix the app
   (never the invariant), and re-verify.

## Known limits in this beta

- **TestKit Cloud is not in this beta.** Cloud is the design default
  (disposable sandbox verification, specified in `docs/CLOUD.md`) and
  is in build; the beta ships Local mode only. There is no cloud login,
  sandbox runner, or dashboard yet — every verification in this release
  runs on your machine under `testkit doctor`'s measured caps.

- The engine binary is installed separately from the plugin (Cargo for
  now; prebuilt release binaries arrive with the first tagged release).
- Receipts carry a SHA-256 integrity hash, not an asymmetric signature:
  tamper-evident, not proof of authorship.
- There is no MCP server yet; hosts drive TestKit through skills, hooks,
  and the CLI. Browser/MCP orchestration stays with the host agent.
- The semantic map needs either the Tree-sitter grammar installed in the
  project or the agent-authored tour (`testkit map --agent-brief`).
- Host live-testing status: engine and hooks are verified on Linux with
  simulated host hook input; Claude Code and ZCode installs are packaged
  to their documented plugin formats and are the first beta checks.

## Feedback that helps most

Host + OS, the exact command or hook that misbehaved, the receipt JSON
(redact evidence), and whether the gate blocked something it should not
have — or let something through it should have blocked. False greens
are P0 bugs against TestKit itself.
