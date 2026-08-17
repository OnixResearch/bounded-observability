## Context

Observability data can leak secrets, create unbounded label sets, exhaust queues, or hide exporter failures. Product-specific meanings differ, but the bounded mechanism is reusable.

The component must keep event meaning and operational policy with each consumer.

## Decisions

### Decision: Use closed versioned envelopes

**Choice:** The core defines separate metric, event, log, and span envelope variants. Profiles declare allowed field names, types, sensitivity classes, and bounds.

**Rationale:** An unrestricted map cannot provide deterministic redaction or cardinality admission.

### Decision: Admit before buffering

**Choice:** Shape, type, redaction, field-count, byte, and cardinality checks run before queue or sink insertion.

**Rationale:** Rejecting unsafe data after buffering already exposes it to memory, diagnostics, and crash dumps.

### Decision: Keep sensitivity explicit

**Choice:** Each field is public, identifier, secret, payload, or forbidden under one versioned profile. Unknown fields fail in closed profiles.

**Rationale:** The utility cannot reliably infer secrets from arbitrary strings.

### Decision: Use deterministic redaction projections

**Choice:** Secret and payload fields are removed or replaced by approved metadata projections before sink delivery.

**Rationale:** Hashing secret values can still create stable correlation and dictionary-attack surfaces.

### Decision: Bound cardinality by admitted identities

**Choice:** The core tracks supplied active-series observations and returns admit, coalesce, sample, or deny decisions under named limits.

**Rationale:** Exporter libraries do not prevent product label explosions by themselves.

### Decision: Make sampling replayable

**Choice:** Sampling uses explicit profile, subject identity, event identity, seed identity, and supplied entropy.

**Rationale:** Hidden randomness makes tests and receipts difficult to replay.

### Decision: Make loss visible

**Choice:** Queue and exporter outcomes distinguish sampled-out, dropped, coalesced, backpressured, failed, and delivery-unknown states.

**Rationale:** Missing telemetry must not appear equal to successful delivery.

### Decision: Separate telemetry from mandatory evidence

**Choice:** Best-effort telemetry can continue after bounded exporter failure. Mandatory evidence profiles return a blocking effect outcome to the consumer shell.

**Rationale:** A logging outage must not stop every application, but an evidence-required operation cannot claim completion without its required record.

### Decision: Use narrow sink ports

**Choice:** Sinks accept only admitted safe envelopes and return bounded batch, backpressure, and delivery observations.

**Rationale:** Transport clients, vendor SDKs, credentials, and storage handles must stay outside the core.

### Decision: Start with in-memory and OpenMetrics adapters

**Choice:** The first adapters provide deterministic local tests and a common pull-based metrics projection. OTLP remains later adapter scope.

**Rationale:** A narrow first cohort gives real integration evidence without a large exporter matrix.

### Decision: Apply the complete Octet error gate

**Choice:** The Rust project will pin one reviewed immutable Octet revision through Nix and enable its complete lint catalog.

**Rationale:** Redaction and bounded buffering need strict source and test checks.

## Risks / Trade-offs

- Explicit field profiles require maintenance when product schemas change.
- Redaction cannot remove secrets hidden inside fields declared public.
- Cardinality denial can reduce diagnostic detail.
- Export success does not prove remote storage or later query availability.
- Telemetry absence does not prove service failure or health.
