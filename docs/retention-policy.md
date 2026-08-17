# Bounded retention policy

Bounded Observability adopts the reviewed `bounded-cache-core` retention contract as a bounded design reference.

- Radicle source: `rad:z2nfMusKusftSrcUTkZD1aX6Mirg8`
- Reviewed revision: `82f6f016d70b11796a6a05183093a9d78ef70232`
- Reviewed paths:
  - `crates/bounded-cache-core/src/bounds.rs`
  - `crates/bounded-cache-core/src/retention.rs`
  - `crates/bounded-cache/src/lib.rs`

## Adopted contract

Every store receives explicit capacity, promotion threshold, high watermark, and low watermark values.

A threshold of `0` selects strict LRU promotion. A threshold of `100` selects FIFO behavior. Values between those boundaries select deterministic lazy promotion.

Trimming starts only when active entries exceed the high watermark. The plan targets the low watermark. Equal high and low watermarks are valid.

Zero capacity is valid and means that the store retains no entries.

Removed payloads move out of the guarded store before any release callback or payload destructor can run.

## Local ownership

Bounded Observability retains envelope meaning, queue behavior, sampling, redaction, exporter outcomes, retention-store synchronization, and release decisions.

The repository does not import the bounded-cache shell. It does not claim source parity, behavioral parity, performance parity, cache correctness, or release eligibility from this reference.
