# Contributing to rulebook-simulator

Rulebook takes part in the [Stellar Wave](https://www.drips.network/wave/stellar) on Drips.

## Find work

1. Pick an issue; the planned ones are in [`docs/wave-issues.md`](docs/wave-issues.md) with complexity
   (`trivial` 100, `medium` 150, `high` 200 points), acceptance criteria and a test command.
2. Comment to ask for it and wait to be assigned. One open assignment per contributor at a time.
3. Scenario semantics live in `rulebook-host` in
   [rulebook-modules](https://github.com/rulebook78/rulebook-modules). If your change needs the host to
   change, say so on the issue first.

## Develop

```bash
cargo fmt --all --check
cargo clippy --all-targets --locked -- -D warnings
cargo test --locked
```

For changes to scenario handling or reports, also run the scenarios against a host and Wasm built from
the matching `rulebook-modules` commit (see the README quick start). Any change to the host report schema
must be documented in both repositories.

- Branch from `main`; Conventional Commits (`feat(cli): ...`, `fix: ...`, `docs: ...`, `test: ...`).
- Add tests for every behaviour you change. `tests/cli.rs` runs the real binary.
- Use synthetic investor data only.

## Pull request

Title in Conventional Commit form; body with what, why, how you tested it, and `Closes #<issue>` so Wave
points are tracked. CI jobs `test` and `scenarios` must pass.

## License

Contributions are licensed under [Apache-2.0](LICENSE).
