## Why

Animus and Molten contain useful bounded observability contracts. Other stack consumers still define metrics, events, redaction, queues, and exporter failures separately.

A shared mechanism can reduce cardinality, memory, and disclosure faults. It must not centralize product health policy or turn telemetry into release evidence.

## What Changes

- Create a product-neutral observability core with standard-library sink and queue shells.
- Define closed, versioned metric, event, log, and span envelopes with explicit field classes and identities.
- Apply field admission and redaction before any value enters a queue, sink, exporter, diagnostic, or receipt.
- Add deterministic cardinality, series, field, event, queue, batch, and byte bounds.
- Add explicit deterministic sampling over supplied identities and entropy.
- Classify accepted, sampled-out, dropped, coalesced, backpressured, exported, exporter-failed, and delivery-unknown outcomes.
- Keep mandatory evidence delivery separate from best-effort telemetry behavior.
- Add in-memory and OpenMetrics adapters plus positive and negative conformance suites.
- Pin the full Octet gate before Rust implementation enters the checked path.

## Impact

- **Sources**: Animus safe observability DTOs and Molten bounded fabric observability
- **Consumers**: stack runtimes, shells, CLIs, services, and local operator tools
- **New component**: `bounded-observability`
- **Authority**: consumers retain event meaning, health policy, alerting, credentials, retention, and evidence decisions
- **Evidence**: telemetry envelopes and exporter receipts do not replace Valence or Cairn evidence
