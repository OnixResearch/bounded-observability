# Implementation evidence

## Scope

The change adds five narrow crates:

- `bounded-observability-identity` owns canonical BLAKE3 framing.
- `bounded-observability-core` owns pure admission and outcome decisions.
- `bounded-observability` owns clock, queue, sink, and exporter ports plus bounded local adapters.
- `bounded-observability-openmetrics` owns safe metric projection.
- `bounded-observability-conformance` owns reusable positive and negative cases.

## Architecture

The safe-envelope constructor is crate-private. Only profile admission can create a `SafeEnvelope`.

The core receives time, entropy, active-series inventories, queue state, and exporter observations as values. It performs no I/O.

Shell ports own clocks, queue mutation, transport, exporter calls, and vendor-error translation. Consumers retain product meaning, health policy, credentials, retention, and evidence authority.

## Source review

`docs/source-inventory.md` records the exact Animus revision `cb68d861c46cf6974f4348ce5546c80a670109a4` and Molten revision `0ccb4026313361aa58dd937aeedcd37ffa4b409d`.

The inventory records paths, licenses, mechanism changes, owner-grant scope, retained authority, and non-claims. No source file was copied verbatim.

## Configuration and quality gates

- Nickel CLI: `1.17.0`
- Nickel source: `1320a983e6c3d1e2fb53dd2464b084b4903b1426`
- Octet revision: `07b96f6f75ea081d1fe1d7163372af37128b3a91`
- Octet mode: deny-all across workspace, all targets, and all features
- Disabled lints: none
- Warning budgets: none
- Finding baselines: none

Typed Nickel positive and negative fixtures cover valid import, zero limits, unknown fields, and secret series labels.

## Conformance

The reusable suite covers:

- all four admitted envelope kinds;
- secret removal and payload metadata projection;
- unknown, duplicate, forbidden, wrong-type, oversized, and version-mismatched input;
- missing sampling entropy and sampled-out outcomes;
- active-series limit denial;
- queue drop, backpressure blocking, sink capacity, and batch bounds;
- OpenMetrics acceptance and wrong-variant rejection;
- exporter failure, partial delivery, delivery uncertainty, and mandatory blocking;
- raw payload and evidence-overclaim rejection in receipts.

## Immutable source

The reviewed implementation object is `9876bad0b64b25aff906bbe1687012cea2a0b80c`.

`Cargo.toml`, `flake.nix`, the exact Nickel profile, source inventory, conformance suite, and strict Octet gate are present in that object. `SOURCE.md` requires Cargo and Nix consumers to select the same full object.

The repository has no configured publication remote. This object is local review evidence, not a stable consumer publication.

## Validation

The following checks passed with remote builders disabled because the configured remote Rust source has a known hash mismatch:

- `cargo test --workspace --all-targets --all-features`
- `cargo clippy --workspace --all-targets --all-features -- -D warnings`
- `cargo check -p bounded-observability-core --target wasm32-unknown-unknown`
- exact Nickel profile typecheck, export freshness, and positive and negative fixtures
- pinned Octet deny-all: zero findings, zero warnings, zero errors
- Cairn proposal, design, and tasks gates

- `nix flake check path:$PWD -L`
- Cairn validation and proposal, design, and tasks gates

The Nix check passed all six local derivations, including Octet, tests, Clippy, formatting, no-std Wasm, and Nickel profile checks.

## Non-claims

This evidence does not prove event truth, metric correctness, product health, exporter delivery, remote retention, alert correctness, evidence validity, or release readiness outside the listed local gates.
