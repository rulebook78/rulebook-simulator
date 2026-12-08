# Wave issues: rulebook-simulator

Planned issues for the Stellar Wave. `scripts/create-issues.sh` turns every `## ` section below into one
GitHub issue: the heading becomes the title, the `Complexity:` and `Type:` lines become the labels
`complexity:<value>` and `type:<value>`, and the rest becomes the body.

Complexity maps to Wave points: `trivial` 100, `medium` 150, `high` 200. Unless an issue says otherwise,
run before opening a pull request:

```bash
cargo fmt --all --check
cargo clippy --all-targets --locked -- -D warnings
cargo test --locked
```

Scenario semantics live in `rulebook-host`, in the
[rulebook-modules](https://github.com/rulebook78/rulebook-modules) repository. Issues that need a host
change say so with "Depends on".

## feat(scenarios): add an EU retail restriction example

Complexity: trivial
Type: feature

### Summary

Add a second worked scenario so reviewers see a pattern other than the fund example: a token open only to
EU residents, with a per-investor cap for retail holders.

### Acceptance Criteria

- [ ] `scenarios/eu-retail.yaml` uses `country-filter` in `allow` mode with the 27 EU member state ISO 3166-1 numeric codes, and `max-balance`.
- [ ] At least six steps, including one rejected by each configured module and one allowed transfer between two EU investors.
- [ ] Every expectation matches when run with the current host (the `scenarios` CI job runs every file in `scenarios/`).
- [ ] The README lists the scenario and what it shows.

### Tech Stack

YAML.

### Test

`cargo run --locked -- simulate scenarios/eu-retail.yaml --host <rulebook-host> --wasm-dir <wasm dir>`

## feat(cli): run every scenario in a directory

Complexity: trivial
Type: feature

### Summary

`rulebook simulate` takes file paths only. Accept a directory and run every `*.yaml` / `*.yml` file in it,
sorted by name, so CI can point at `scenarios/` without shell globbing (which does not work the same on
Windows).

### Context

`src/main.rs`, `SubcommandArgs::Simulate` and `run`.

### Acceptance Criteria

- [ ] A directory argument expands to its YAML files in name order; files and directories can be mixed.
- [ ] An empty directory is a configuration error (exit code 2) with a clear message.
- [ ] Tests in `tests/cli.rs` for both cases.
- [ ] README updated.

### Tech Stack

Rust, clap 4.

### Test

`cargo test --locked`

## feat(cli): write the report to a file and to the GitHub step summary

Complexity: trivial
Type: feature

### Summary

Add `--output <path>` so reports can be kept as CI artifacts without shell redirection, and document how
to append the Markdown report to `$GITHUB_STEP_SUMMARY`.

### Acceptance Criteria

- [ ] `--output` writes the selected format to the file; stdout stays empty in that case.
- [ ] The exit code is unchanged (0 matched, 1 differed, 2 error).
- [ ] An unwritable path is exit code 2.
- [ ] Tests and README section "Using the simulator in CI".

### Tech Stack

Rust.

### Test

`cargo test --locked`

## feat(cli): JUnit XML report format

Complexity: medium
Type: feature

### Summary

CI systems display JUnit XML natively. Add `--format junit`: one `<testsuite>` per scenario, one
`<testcase>` per step, a `<failure>` with expected, observed and error code when a step differs.

### Context

`src/main.rs`: `Format`, `write_markdown`. Escape XML text and attributes. Avoid a heavy dependency; a small
writer is enough.

### Acceptance Criteria

- [ ] `--format junit` output validates against the common JUnit schema (testsuites/testsuite/testcase/failure).
- [ ] Names and messages with `<`, `>`, `&`, `"` are escaped; a unit test covers it.
- [ ] Exit codes unchanged.
- [ ] README documents the format.

### Tech Stack

Rust.

### Test

`cargo test --locked`

## test(cli): end-to-end tests with a fake host

Complexity: medium
Type: test

### Summary

`tests/cli.rs` covers errors that happen before the host starts. The paths after it (host exit code
non-zero, malformed host JSON, `schema` other than 1, a report with a failed step giving exit code 1) are
only exercised in the `scenarios` CI job with the real host.

### Context

Build a tiny fake host as an extra binary target or test helper (for example `tests/fake_host.rs` compiled
through a `[[bin]]` with `test = false`) that prints a canned report chosen by an environment variable.
It must work on Linux, macOS and Windows.

### Acceptance Criteria

- [ ] Tests for: all steps matched (exit 0), one step differed (exit 1), host exits non-zero (exit 2, host stderr shown), invalid JSON (exit 2), schema 2 (exit 2).
- [ ] Markdown and JSON output checked for the exit-0 case.
- [ ] Runs in the existing `test` CI job without the real host.

### Tech Stack

Rust, cargo integration tests.

### Test

`cargo test --locked`

## chore(deps): replace the unmaintained serde_yaml

Complexity: trivial
Type: chore

### Summary

The simulator parses YAML with `serde_yaml` 0.9, which its author marked as no longer maintained in 2024.
Move to a maintained parser and keep the behaviour.

### Acceptance Criteria

- [ ] A maintained YAML crate replaces `serde_yaml`; the choice and its license are noted in the pull request.
- [ ] `scenarios/fund.yaml` gives the same report (the `scenarios` CI job passes).
- [ ] A unit test converts a YAML scenario with nested maps and lists to the same JSON as before.

### Tech Stack

Rust.

### Test

`cargo test --locked`

## feat(scenarios): investor identities with claim topics

Complexity: high
Type: feature

### Summary

Scenarios can only give an investor a country. Real SEP-57 tokens also require claims (for example KYC or
accreditation) from trusted issuers. Let a scenario declare claim topics and issuers, give investors
claims, and expect a step to be blocked by identity verification.

### Context

- Depends on a rulebook-modules issue that adds a claim-aware identity verifier to `simulator-host` (the current `testkit` verifier only checks registration).
- The scenario schema is parsed by `rulebook-host`; this repository documents the format, adds an example and renders the new outcome.

### Acceptance Criteria

- [ ] Scenario fields `identity.topics`, `identity.issuers` and per-investor `claims` documented in the README.
- [ ] `expect: { blocked_by: identity }` rendered in Markdown and JSON reports.
- [ ] `scenarios/accredited-only.yaml` with a passing and a blocked investor; the `scenarios` CI job passes.

### Tech Stack

Rust, YAML; host side in rulebook-modules.

### Test

`cargo test --locked` and the `scenarios` CI job.
