# TestKit — Cloud + Local spec (two modes only)

## The model in one line
Agent writes code on your machine and orchestrates browser/MCP. TestKit verifies either **in a cloud sandbox** (default) or **on your local machine** (option). Gate passes → you deploy to wherever the app lives (Vercel, Render, VPS, AWS). Deploy target is not a TestKit mode.

Removed as modes: VPS-as-test-host, CI-as-test-host, preview-as-test-host. CI/preview remain deploy/operate evidence sources the host agent watches, not places TestKit runs verification.

## Mode 1 — TestKit Cloud (default, SaaS)
- Thin plugin in host agent (Claude Code, ZCode, OpenCode, Antigravity): skills, hooks, gate. No heavy local execution.
- On verify: upload project snapshot or git diff (respect .gitignore, exclude secrets/.env), provision disposable sandbox (Daytona/E2B class), install deps, run scenarios: unit/integration, http/process/agent/load, browser checks, security/isolation checks.
- Sandbox sizes chosen by TestKit from project profile (never user-declared RAM): small/medium/large envelopes; load ramps inside sandbox; capped = NOT_PROVEN with remedy, same honesty rule.
- Receipts returned to local ledger + cloud dashboard (projects, history, gate status, team). Sandbox destroyed after run; code encrypted in transit/at rest, never trained on, deletion stated plainly.
- Test env vars only; production secrets never uploaded. Cost caps per user/project, run timeout, concurrency limits.
- Pricing: free tier (limited sandbox-minutes), paid per sandbox-minute/run or monthly plans. Compute cost ~$0.17/hr at 2vCPU/4GB class; margin on top.
- Works on lightweight machines; nothing to install beyond plugin + login/API key.

## Mode 2 — TestKit Local (open source)
- Same skills/hooks/gate/receipts, engine runs on user's machine.
- `testkit doctor` measures hardware, classifies low/mid/high, caps load, kills runaway processes (host safety). User never declares RAM/storage.
- For privacy, offline, self-hosted, contributors. No account, no upload.

## Shared contract (both modes identical)
- Intent → invariants/scenarios → verify → receipts → gate. Empty ledger blocks; NOT_PROVEN P0/HIGH blocks; tampered receipt blocks.
- Skills teach discipline (architect, adopt, deploy, operate + core); engine verifies. Host agent is operator; TestKit is evidence/gate layer.
- Receipt format identical cloud/local so a project can switch modes without losing history.

## Flow
1. Agent builds locally, orchestrates UI/browser/MCP.
2. Verify (cloud sandbox default, or local).
3. Fix loop until gate passes with receipts.
4. Deploy to target (Vercel/Render/VPS/AWS/own machine).
5. Operate: host agent watches Supabase/Vercel/CI/Sentry/logs; incidents become new scenarios; re-verify in sandbox before redeploy.

## Build order
1. Sandbox runner prototype (one provider, upload→run demo scenarios→receipts→destroy).
2. Cloud API + auth + dashboard minimal (projects, runs, receipts, billing caps).
3. Plugin cloud mode flag (`testkit verify --cloud` default when logged in, `--local` override).
4. Pricing/free tier, trust page (encryption, deletion, no training).
5. ~~Remove VPS/CI/preview test-host language from docs/skills.~~ Done:
   deploy/architect/operate skills, predeploy commands/workflows,
   README, template, changelog, and engine remedy messages now state
   the two modes. (`docs/SOURCE-OF-TRUTH.md` remains the long-range
   vision record and still describes older tiers.)

## Sandbox runner prototype (implemented)

`testkit verify --cloud` runs verification in a disposable Daytona sandbox;
`testkit verify --local` (default) runs on this machine. The provider seam
(`SandboxProvider` trait in `crates/testkit-cli/src/commands/cloud.rs`) is
provider-agnostic: E2B and bring-your-own-sandbox adapters implement the
same trait later.

Flow: snapshot the project (respecting `.gitignore` via `git ls-files`;
secret-shaped files, `.git`, build output, and prior receipts/evidence are
always excluded) → create ephemeral sandbox (auto-delete on stop) → upload
snapshot tar → run the same testkit binary's `verify --local --heavy` inside
→ fetch receipts into the local `.testkit/receipts/` ledger → destroy the
sandbox on every path, success or failure. Timeout (default 600s) and an
estimated-cost cap (default $0.50) are checked before creation.

### Setup (Daytona free credits)

1. Create a Daytona account (free credits are offered to new accounts;
   no card needed for the starter tier at time of writing).
2. Generate an API key in the Daytona dashboard.
3. Export it — never commit it:

   ```sh
   export DAYTONA_API_KEY="..."
   testkit verify --cloud
   # optional caps:
   testkit verify --cloud --cloud-timeout 300 --cloud-max-cost-usd 0.25
   ```

Offline smoke test of the whole flow without a key (local mock, clearly
labelled, not cloud proof):

```sh
TESTKIT_SANDBOX_PROVIDER=fake testkit verify --cloud
```

### Trust and deletion

- Only the snapshot uploads; `.env*`, keys, and credential-shaped files are
  excluded by construction, and production secrets must never be placed in
  the project tree.
- The sandbox is ephemeral and destroyed after every run; receipts are the
  only artifact fetched back.
- The shipped binary inside the sandbox is the same testkit build, so cloud
  and local receipts share one format and one gate.
- Known prototype limit: the host binary must run on Linux in the sandbox
  (x86_64/aarch64). A Windows/macOS host build fails loudly inside the
  sandbox; cross-built Linux binaries are the fix before public beta.
