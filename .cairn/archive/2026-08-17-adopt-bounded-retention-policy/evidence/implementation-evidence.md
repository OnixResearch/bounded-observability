# Implementation evidence

## Reviewed reference

- Radicle source: `rad:z2nfMusKusftSrcUTkZD1aX6Mirg8`
- Reviewed revision: `82f6f016d70b11796a6a05183093a9d78ef70232`
- Reviewed contract paths:
  - `crates/bounded-cache-core/src/bounds.rs`
  - `crates/bounded-cache-core/src/retention.rs`
  - `crates/bounded-cache/src/lib.rs`

The implementation uses this source as a bounded contract reference. It does not import the bounded-cache shell or claim parity.

## Local policy

`bounded-observability-core::hysteresis` requires explicit capacity, promotion threshold, high watermark, and low watermark values.

The pure core:

- rejects missing bounds;
- rejects percentages above `100`;
- rejects a high watermark below the low watermark;
- accepts equal watermarks;
- accepts zero capacity as a retain-nothing boundary;
- maps threshold `0` to strict LRU and threshold `100` to FIFO;
- starts trimming only above the high watermark;
- targets the low watermark without reading clocks, memory, or scheduler state;
- rejects behavioral-parity evidence claims.

## Deferred release

`bounded-observability::DeferredStore` allocates the deferred payload vector before locking. It moves selected values under synchronization and runs the release callback after the guard ends.

Rejected insert values return to the caller in `RejectedValue<T>`. They do not destruct inside the synchronization boundary.

The conformance drop probe observes the real trim-boundary state from its destructor. It passes only when payload destruction occurs after unlock.

## Verification

The retention matrix passes six positive or boundary cases and five negative cases. Coverage includes in-bounds retention, hysteresis, strict LRU, FIFO, zero capacity, deferred destruction, missing bounds, reversed watermarks, out-of-range percentages, reference overclaims, and stale plans.

The following checks passed with remote builders disabled because the configured remote Rust source has a known hash mismatch:

- `cargo test --workspace --all-targets --all-features`
- `cargo clippy --workspace --all-targets --all-features -- -D warnings`
- `cargo check -p bounded-observability-core --target wasm32-unknown-unknown`
- pinned Octet deny-all: zero findings, warnings, and errors

- `nix flake check path:$PWD -L`

The Nix check passed tests, Clippy, formatting, no-std Wasm, Nickel profile validation, and the pinned Octet deny-all gate. Cairn validation and all change gates pass before archive.

## Non-claims

This evidence does not prove parity with bounded-cache, cache correctness, performance, product health, exporter delivery, remote retention, or release readiness outside the listed gates.
