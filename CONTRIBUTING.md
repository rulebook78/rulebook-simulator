# Contributing

Run `cargo fmt --all --check`, `cargo clippy --all-targets --locked -- -D warnings`, and `cargo test --locked`. For changes to scenario handling, also run `scenarios/fund.yaml` with the matching companion host and Wasm artifacts. Document any change to the host report schema in both repositories.
