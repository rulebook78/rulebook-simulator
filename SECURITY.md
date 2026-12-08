# Security policy

The simulator is pre-1.0 and unaudited. It runs offline and signs nothing, but it executes the host binary
and Wasm you point it at.

## Reporting

Report vulnerabilities privately through the repository's **Security** tab (**Report a vulnerability**).
Do not open a public issue. Include the version, the scenario (with synthetic data) and the steps to
reproduce. Vulnerabilities in the module contracts or in `rulebook-host` belong to
[rulebook-modules](https://github.com/rulebook78/rulebook-modules/security).

## Scope

In scope: the `rulebook` CLI, scenario parsing, process handling of the host, and report rendering (for
example Markdown injection through scenario names).

Out of scope: results that differ from a deployment whose configuration or versions differ from the
scenario; legal interpretation of results.

## Safe use

- Use synthetic investor records in scenarios, logs and issue attachments.
- Only run a `rulebook-host` binary and Wasm modules built from a source you trust.

## Supported versions

Only the latest `main`.
