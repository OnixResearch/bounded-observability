# Bounded Observability

Bounded Observability will provide product-neutral admission, redaction, sampling, cardinality control, backpressure classification, and exporter contracts.

A pure core will admit safe metric, event, log, and span envelopes. Thin shells will own queues, clocks, transport, persistence, and exporters.

## Status

This repository is incubating. It contains a Cairn implementation package and no Rust implementation.

Stable publication requires in-memory and OpenMetrics adapters plus independent Animus and Molten pilots.

## Planned components

- `bounded-observability-core`: a `no_std + alloc` functional core for safe envelopes and deterministic admission decisions.
- `bounded-observability`: standard-library queue and sink ports with bounded in-memory adapters.
- `bounded-observability-openmetrics`: an optional OpenMetrics projection adapter.
- `bounded-observability-conformance`: reusable positive and negative adapter tests.

Human-authored profiles will use typed Nickel. Runtime Rust will consume checked generated values.

## Claim boundary

An admitted envelope will satisfy the selected shape, redaction, sampling, and cardinality profile.

It will not prove event truth, service health, evidence validity, exporter delivery, alert correctness, or absence of unclassified secrets.

## License

MIT. See `LICENSE`.

## References

- [Animus](https://github.com/OnixResearch/animus) — safe observability DTO and authority-scoped sink source.
- [Molten](https://github.com/brittonr/aspen) — bounded canonical metrics, events, health, redaction, and exporter-failure source.
- [Valence](https://github.com/OnixResearch/valence) — evidence identity boundary that observability must not replace.
