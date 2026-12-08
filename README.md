# Rulebook Simulator

[![CI](https://github.com/rulebook78/rulebook-simulator/actions/workflows/ci.yml/badge.svg)](https://github.com/rulebook78/rulebook-simulator/actions/workflows/ci.yml)
[![License: Apache-2.0](https://img.shields.io/badge/license-Apache--2.0-blue.svg)](LICENSE)

**Documentation:** <https://joseph-6.gitbook.io/rulebook-documentation/>

Test the transfer rules of a Stellar SEP-57 permissioned token before you deploy them. Write investors
and operations in YAML; the simulator runs them against the compiled
[Rulebook compliance modules](https://github.com/rulebook78/rulebook-modules) and reports, step by step,
which operation went through and which rule blocked which.

> The simulator evaluates configured technical controls. It is not legal advice. Have qualified reviewers
> interpret the results for any legal or regulatory use.

## Why it matters for Stellar

SEP-57 tokens enforce compliance rules on every mint, transfer and burn through Soroban modules. A wrong
cap or a missing country blocks real investors or lets the wrong ones in, and a reverted transaction
leaves no event to explain why. The simulator runs the **same Wasm** an issuer deploys, on an
OpenZeppelin SEP-57 token in a local Soroban environment, so an issuer, transfer agent or reviewer can
check the rules offline and keep the report as evidence.

## How it works

```
scenario.yaml ─▶ rulebook (this repo) ─JSON─▶ rulebook-host (rulebook-modules) ─▶ local Soroban env
                     │                                    loads rulebook_*.wasm, OpenZeppelin token
                     ◀──────────── JSON report (schema 1) ───────────┘
                     └─▶ Markdown or JSON report, exit code 0 / 1 / 2
```

`rulebook` converts YAML to JSON, starts `rulebook-host` from the matching `rulebook-modules` build, and
renders its report. Nothing touches a network and no keys are used.

## Quick start

Install Rust 1.91 or newer and Stellar CLI 27.1.0. Clone both repositories as siblings and build the host
and the module Wasm from the same `rulebook-modules` commit:

```sh
git clone https://github.com/rulebook78/rulebook-modules
git clone https://github.com/rulebook78/rulebook-simulator
rustup target add wasm32v1-none
cd rulebook-modules
cargo build --locked -p rulebook-host
stellar contract build --locked
cd ../rulebook-simulator
cargo run --locked -- simulate scenarios/fund.yaml \
  --host ../rulebook-modules/target/debug/rulebook-host \
  --wasm-dir ../rulebook-modules/target/wasm32v1-none/release
```

On Windows, append `.exe` to the host filename. Add `--format json` for a JSON array of reports. Pass
several scenario paths to evaluate them in order. Set `RULEBOOK_HOST` and `RULEBOOK_WASM_DIR` instead of
the flags to reuse build paths.

Output for [`scenarios/fund.yaml`](scenarios/fund.yaml) (holder cap 2, balance cap 1000, 30-day lockup,
German and French investors only):

```
## Fund with a holder cap and lockup

**All expectations matched**

| Step | Operation | Expected | Observed | Error code | Match |
| --- | --- | --- | --- | --- | --- |
| 1 | mint 1 to dan | country-filter | country-filter | 386 | yes |
| 2 | mint 1001 to anna | max-balance | max-balance | 393 | yes |
| 3 | mint 800 to anna | ok | ok | — | yes |
| 4 | mint 100 to ben | ok | ok | — | yes |
| 5 | mint 1 to chloe | max-holders | max-holders | 910 | yes |
| 6 | transfer 1 from anna to ben | lockup | lockup | 920 | yes |
| 7 | advance 30 day(s) | ok | ok | — | yes |
| 8 | transfer 800 from anna to ben | ok | ok | — | yes |
| 9 | transfer 100 from ben to chloe | ok | ok | — | yes |
| 10 | burn 1 from chloe | ok | ok | — | yes |
```

Final balances: `anna=0`, `ben=800`, `chloe=99`, `dan=0`.

| Exit code | Meaning |
| --- | --- |
| 0 | Every expectation matched |
| 1 | At least one scenario produced a different result |
| 2 | A scenario or runtime configuration error prevented evaluation |

## Scenario format

- `name` labels the report. `investors` maps names to numerical ISO 3166-1 country codes, for example `276` for Germany.
- `token.modules` lists enabled rules in registration order. `max-holders` and `max-balance` take `max`. `lockup` takes `days` and optional `lock_received`. `country-filter` takes `mode` (`allow` or `block`) and `countries`.
- Each step has one of `mint`, `burn`, `transfer`, or `advance`, plus `expect: ok` or `expect: { blocked_by: <rule> }`. Quantities are positive integer base units. `advance` moves the test ledger timestamp forward by the requested number of days.
- Each rejected step reports its contract error code. Unknown codes are shown as `contract error <code>`.
- Unknown fields are rejected.

The full reference is in the
[rulebook-modules docs](https://github.com/rulebook78/rulebook-modules/blob/main/docs/reference/simulator-host.md),
and the step-by-step reviewer guide in
[Compliance reviewers](https://github.com/rulebook78/rulebook-modules/blob/main/docs/guides/compliance-reviewer.md).

## Using it in CI

The `scenarios` job in [`.github/workflows/ci.yml`](.github/workflows/ci.yml) checks out
`rulebook-modules`, builds the host and the Wasm, runs every file in `scenarios/` and writes the Markdown
report to the GitHub step summary. Copy it to run your own scenarios on every change to your rules.

## Compatibility and limits

| Component | Version |
| --- | --- |
| rulebook-host | from rulebook-modules 0.1.0 (report schema 1) |
| soroban-sdk (host) | 28.0.0 |
| OpenZeppelin Stellar Contracts (host) | 0.8.0 |
| Stellar CLI | 27.1.0 |

- Authorizations are mocked and the identity verifier only checks registration, not claims.
- One wallet per investor; no forced transfers, recoveries, investor classes or presets yet.
- A report is only as good as the match between the scenario and the deployed configuration.

## Security

Use synthetic investor data. Only run a host binary and Wasm built from a source you trust. See
[SECURITY.md](SECURITY.md).

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md) and the planned [Wave issues](docs/wave-issues.md).

## Maintainers

| Maintainer | GitHub |
| --- | --- |
| ndyugwu | [@ndyugwu](https://github.com/ndyugwu) |

## Contributors

[![Contributors](https://contrib.rocks/image?repo=rulebook78/rulebook-simulator)](https://github.com/rulebook78/rulebook-simulator/graphs/contributors)

## License

[Apache-2.0](LICENSE) · [Changelog](CHANGELOG.md)
