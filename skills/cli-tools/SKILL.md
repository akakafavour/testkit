---
name: cli-tools
description: >-
  Design and build CLI tools people love and agents can drive. Use when the
  user says "build a CLI", "command line tool", "developer tool", "terminal
  app", or when an archetype/interview reveals the product surface is a
  terminal. Covers command grammar, help as product, exit codes, --json,
  config precedence, distribution, and process-scenario proof.
license: MIT
allowed-tools: Bash Read Grep
---

# CLI Tools Skill

A CLI is a product whose UI is text and whose users include scripts
and agents. Every convention below exists because breaking it breaks
someone's automation at 3am. Design the grammar before the code, and
prove it with `process` scenarios like any other invariant.

## Command grammar

- **Noun-verb or verb-noun — pick one and never mix.** `tool user add`
  or `tool add-user`; consistency is learnability. Group by resource
  once past ~8 commands; keep the top level small.
- Flags: long form always (`--output`), short form for the frequent
  few (`-o`). Boolean flags never take values; `--no-color` style
  negations for defaults users must override. Positional args only
  for the obvious object; everything else is a named flag.
- Destructive commands require explicit confirmation interactively
  and `--yes`/`--force` non-interactively — never prompt when stdin
  is not a TTY; fail with the remedy instead.
- Reserved forever: `--help`, `--version`, `--json`, `--quiet`,
  `--verbose`, `--config`. A subcommand that redefines them is a bug.

## Output discipline

- **stdout is data, stderr is commentary.** Progress, warnings, and
  logs go to stderr; the result goes to stdout so piping works.
- **`--json` on every data command**: stable schema, versioned,
  documented. Human tables are a rendering of the same data, never
  the only form. Agents and scripts are first-class users.
- Color and spinners only when stdout is a TTY; respect `NO_COLOR`
  and `TERM=dumb`. Never emit ANSI into a pipe.
- **Exit codes are API**: 0 success, 1 general failure, 2 usage
  error; document any others (e.g. 3 blocked-by-gate) and never
  change their meaning in a minor release.
- Errors state what happened, why, and the exact remedy command.
  "Error: invalid input" is a defect; "config file X line 4: unknown
  key 'timout' — did you mean 'timeout'?" is a product.

## Help is the product

- `--help` at every level, with examples first, flags second. The
  first screen teaches the 80% path; man pages / docs carry depth.
- Unknown command/flag suggests the nearest match ("did you mean
  `verify`?") and exits 2.
- Shell completions for bash/zsh/fish/PowerShell, generated from the
  same grammar definition so they cannot drift.

## Config and environment

- Precedence, documented and tested: flags > environment > project
  config > user config > defaults. Secrets only from env or secret
  store, never config files committed to repos, never echoed back.
- `tool doctor`-style self-check: measures environment, states what
  is missing and how to fix it. Users should never declare machine
  facts the tool can measure.

## Distribution and versioning

- Ship prebuilt binaries per OS/arch via tagged releases (the
  TestKit release workflow is the pattern), plus the ecosystem
  channel users expect: brew, cargo, npm, winget, apt — pick by
  audience, automate all of them from the tag.
- Semantic versioning with a changelog users actually read;
  deprecations warn for at least one minor cycle with the replacement
  named, and `--json` schemas version independently.
- Telemetry is opt-in, documented field-by-field, and off in CI.
  A dev tool that phones home silently loses its users permanently.

## Proof

- Every command/flag/exit-code/error-remedy above becomes a
  `process` scenario: run it, assert exit code and output markers,
  in the sandbox across OSes where the host allows.
- Golden-file tests for `--help` and `--json` schemas; a diff is a
  deliberate decision, reviewed like an API change.
- The gate blocks release when CLI contract scenarios fail — a
  broken flag is a breaking change, whatever the diff size.
