# Contributing to TestKit

TestKit is open source under the MIT license. Contributions are welcome —
especially host adapters, scenario kinds, extractors, and false-green
reports. A false green (the gate passing when proof is missing or wrong)
is a P0 bug against TestKit itself.

## Ground rules

- **Truth alignment:** documentation may only claim what the engine
  actually does. If you add a claim, add the behaviour and a test.
- **Host neutrality:** TestKit is not an agent and must not depend on one
  host. Host-specific code belongs in adapters, commands, and workflows —
  never in the engine's verdict path.
- **Host safety:** verification must never overload the machine running
  it. New execution paths need caps, timeouts, and a stop mechanism.
- **No receipt tampering:** receipts are append-only evidence. Changes
  that let a failure be edited into a pass will not be merged.
- **Secrets stay out:** scenarios, evidence, receipts, issues, and PRs
  must never contain tokens, passwords, or unredacted personal data.

## Development

```sh
git clone https://github.com/akakafavour/testkit
cd testkit
cargo test --workspace
cargo build --release
```

Linux first, then Windows, then macOS. CI runs the workspace tests and a
release build on Ubuntu and Windows for every push and pull request.

Try the demo before and after your change:

```sh
cp -r examples/demo /tmp/testkit-demo && cd /tmp/testkit-demo
testkit init --path . && cp scenarios/*.json .testkit/scenarios/
node tools/mock-server.mjs &
testkit verify --limit 4 && testkit gate
```

## Pull requests

- One concern per PR; describe the promise it keeps or fixes.
- Add or update tests for engine behaviour; update README/CHANGELOG when
  user-visible behaviour changes.
- Skills and workflows are product surface: keep frontmatter valid
  (`name` matches the folder, description says when to use it), and keep
  instructions host-neutral unless the file is a host adapter.
