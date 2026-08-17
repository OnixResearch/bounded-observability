## Phase 1: Envelope and policy boundary

- [x] [serial] r[onix.observability.envelope_contract] Define closed metric, event, log, and span envelopes with canonical identities.
- [x] [serial] r[onix.observability.sensitivity_profile] Define field classes, allowed projections, and closed-profile behavior.
- [x] [serial] r[onix.observability.sink_port] Define narrow sink, queue, clock, and exporter ports with bounded errors.
- [x] [serial] r[onix.observability.source_inventory] Record exact Animus and Molten source patterns, revisions, licenses, changes, and non-claims.
- [x] [serial] r[onix.observability.source_revision] Create immutable Cargo and Nix source boundaries.
- [x] [serial] r[onix.observability.quality_gate] Pin Octet, add the deny-all hook, and connect the error gate to `nix flake check`.

## Phase 2: Core admission and outcomes

- [x] [parallel] r[onix.observability.redaction] Implement deterministic field admission and metadata-only projections.
- [x] [parallel] r[onix.observability.cardinality] Implement series, field, event, and active-identity bounds.
- [x] [parallel] r[onix.observability.sampling] Implement deterministic sampling over explicit identities and entropy.
- [x] [parallel] r[onix.observability.backpressure] Implement queue, batch, byte, drop, coalesce, and backpressure outcomes.
- [x] [serial] r[onix.observability.delivery_semantics] Separate best-effort telemetry outcomes from mandatory evidence outcomes.
- [x] [serial] r[onix.observability.receipt_boundary] Implement metadata-only admission and delivery receipts.
- [x] [serial] r[onix.observability.functional_core] Keep clocks, queues, threads, files, networks, exporters, credentials, and persistence outside the core.

## Phase 3: Adapters and conformance

- [x] [parallel] r[onix.observability.sink_port] Implement bounded no-op and in-memory sink adapters.
- [x] [parallel] r[onix.observability.openmetrics_adapter] Implement the optional OpenMetrics projection adapter.
- [x] [parallel] r[onix.observability.conformance.positive] Add admitted metrics, events, logs, spans, sampling, batching, and export fixtures.
- [x] [parallel] r[onix.observability.conformance.negative] Add unknown-field, secret, cardinality, oversized, queue-full, exporter-failure, and delivery-unknown fixtures.
- [x] [serial] r[onix.observability.receipt_boundary] Add mutation tests that reject forbidden payloads and evidence overclaims.
- [x] [serial] r[onix.observability.source_revision] Run focused suites, Octet, Clippy, Cairn gates, and `nix flake check -L`.
