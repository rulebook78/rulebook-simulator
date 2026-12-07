# Rulebook Simulator

Run cases for Stellar SEP-57 compliance modules before choosing a policy for your token. The simulator reads YAML and reports each expected and observed result. Its companion host runs the compiled module Wasm against an OpenZeppelin RWA token in a local Soroban test environment.

## Quick start

Install Rust 1.91 or newer and clone both [Rulebook repositories](https://github.com/rulebook78) as siblings. Build the host and the four module artifacts from the same version of `rulebook-modules`.

```sh
rustup target add wasm32v1-none
cd rulebook-modules
cargo build --locked -p rulebook-host
cargo build --locked --release --target wasm32v1-none \
  -p rulebook-max-holders -p rulebook-max-balance -p rulebook-lockup -p rulebook-country-filter
cd ../rulebook-simulator
cargo run --locked -- simulate scenarios/fund.yaml \
  --host ../rulebook-modules/target/debug/rulebook-host \
  --wasm-dir ../rulebook-modules/target/wasm32v1-none/release
```

On Windows, append `.exe` to the host filename. Add `--format json` to get a JSON array of reports. Pass more than one scenario path to evaluate cases in order. Set `RULEBOOK_HOST` and `RULEBOOK_WASM_DIR` to reuse build paths across invocations.

The [fund scenario](scenarios/fund.yaml) exercises the holder cap, balance cap, lockup, and country filter. It includes allowed transfers and rejected operations. The final balances are `anna=0`, `ben=800`, `chloe=99`, and `dan=0`.

| Exit code | Meaning |
| --- | --- |
| 0 | Every expectation matched |
| 1 | At least one scenario produced a different result |
| 2 | A scenario or runtime configuration error prevented evaluation |

## Scenario format

- `name` labels the report. `investors` maps names to numerical ISO 3166-1 country codes, for example `276` for Germany.
- `token.modules` lists enabled rules in evaluation order. `max-holders` and `max-balance` take `max`. `lockup` takes `days` and optional `lock_received`. `country-filter` takes `mode` (`allow` or `block`) and `countries`.
- Each step has one of `mint`, `burn`, `transfer`, or `advance`, plus `expect: ok` or `expect: { blocked_by: <rule> }`. Quantities are positive integer base units. `advance` moves the test ledger timestamp forward by the requested number of days.
- Each rejected step reports its contract error code. Unknown rule codes remain visible as contract errors. Use the result for a given deployment only after checking its configuration and dependency versions.

## Compatibility and security

The paired 0.1.0 host uses Soroban SDK 28.0.0 and OpenZeppelin Stellar Contracts 0.8.0. Evaluation stays offline and uses a mock identity verifier and mocked authorizations. Use synthetic records and trusted local Wasm artifacts. [Security policy](SECURITY.md)

The simulator evaluates configured technical controls. Have qualified reviewers interpret the results for any legal or regulatory use.

[Contributing](CONTRIBUTING.md) · [Changelog](CHANGELOG.md) · [Apache-2.0 license](LICENSE)
