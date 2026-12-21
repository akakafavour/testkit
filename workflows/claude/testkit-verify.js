// TestKit verification as a Claude Code dynamic workflow.
// Save to .claude/workflows/testkit-verify.js in a governed project, then
// run /testkit-verify. The workflow orchestrates subagents; TestKit's
// engine and gate remain the authority on proof.
export const meta = {
  name: 'testkit-verify',
  description: 'Verify invariants with parallel evidence gathering, then gate',
  phases: [
    { title: 'Ground', detail: 'doctor, map, invariant inventory' },
    { title: 'Verify', detail: 'run scenarios, gather agent evidence' },
    { title: 'Gate', detail: 'receipts and ship decision' },
  ],
}

phase('Ground')
const ground = await agent(
  'Run `testkit doctor` and `testkit map` in this project. List the hard ' +
    'invariants in .testkit/brain/architecture.md and which surfaces from ' +
    'the map have no scenario watching them. Do not edit app code.',
  { label: 'ground' },
)

phase('Verify')
const results = await parallel([
  () =>
    agent(
      'Run `testkit verify` for process/http/load scenarios. Report every ' +
        'receipt verdict. Respect the host safety caps doctor reported; ' +
        'never pass --heavy without explicit user approval.',
      { label: 'engine-scenarios' },
    ),
  () =>
    agent(
      'For each agent-kind scenario, perform the flow with browser/MCP ' +
        'tools and write the declared evidence exactly where the scenario ' +
        'says. Never fabricate evidence. Then run `testkit verify` for ' +
        'those scenarios and report the receipts.',
      { label: 'agent-evidence' },
    ),
  () =>
    agent(
      'Run the security pass: authorization, tenancy, injection, session, ' +
        'webhook, and secret-hygiene boundaries from the architecture ' +
        'contract. Report findings with reproduction steps.',
      { label: 'security' },
    ),
])

phase('Gate')
const gate = await agent(
  'Run `testkit gate --json`. Report blocked or passed, the blocking ' +
    'receipt ids, and the exact next fix for each. A blocked gate means ' +
    'do not commit, push, merge, publish, or deploy.',
  { label: 'gate' },
)

return { ground, results, gate }
