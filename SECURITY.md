# Security Policy

## Reporting

Please report vulnerabilities privately to the repository owner through
GitHub's private vulnerability reporting (Security tab → Report a
vulnerability) rather than opening a public issue. Include the host/OS,
TestKit version, a reproduction, and the impact. False greens — ways to
make the gate pass without valid proof — are treated as security issues.

## Trust model

- **Scenarios are code.** A `process` scenario runs the program it names;
  an `agent` scenario trusts evidence the operator agent wrote. Only run
  TestKit in repositories whose scenarios you have reviewed, the same way
  you would review a Makefile or CI workflow.
- **Hooks run commands.** Review hook configuration before enabling it in
  any host. TestKit's hooks only invoke the `testkit` binary.
- **Receipts are tamper-evident, not signed.** The SHA-256 integrity hash
  proves a receipt was not modified after it was written; it does not
  prove who wrote it. There is no signing key in this version.
- **Evidence may be sensitive.** `.testkit/evidence/` and
  `.testkit/scratch/` are git-ignored by `testkit init`. Keep screenshots,
  traces, and transcripts out of public issues; redact secrets and
  personal data before sharing receipts.
- **Load generation is capped by default** to protect the host and the
  target. `--heavy` lifts the caps and should only be used against
  targets you own or are authorised to load-test.
