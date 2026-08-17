# Bounded Observability Specification

## Purpose

Defines the `bounded-observability` capability.

## Requirements

### Requirement: Closed observability envelopes
r[onix.observability.envelope_contract] Every metric, event, log, and span envelope MUST use a versioned closed variant with explicit subject, operation, profile, time, field, and envelope identities.

#### Scenario: Valid envelope is admitted
r[onix.observability.envelope_contract.valid]
- GIVEN an envelope with an allowed variant and complete normalized fields
- WHEN envelope admission runs
- THEN the core derives one canonical identity

#### Scenario: Variant mismatch fails
r[onix.observability.envelope_contract.variant]
- GIVEN metric fields in a log-only profile
- WHEN envelope admission runs
- THEN admission fails

#### Scenario: Unknown version fails
r[onix.observability.envelope_contract.version]
- GIVEN an envelope with an unsupported schema version
- WHEN envelope admission runs
- THEN admission fails

### Requirement: Explicit sensitivity profile
r[onix.observability.sensitivity_profile] Every allowed field MUST declare its name, type, sensitivity class, projection, byte bound, and cardinality role.

#### Scenario: Declared public field passes
r[onix.observability.sensitivity_profile.public]
- GIVEN a public field that matches its declared type and bound
- WHEN field admission runs
- THEN the field is eligible for its selected projection

#### Scenario: Unknown field fails closed
r[onix.observability.sensitivity_profile.unknown]
- GIVEN an undeclared field under a closed profile
- WHEN field admission runs
- THEN admission fails before buffering

#### Scenario: Wrong type fails
r[onix.observability.sensitivity_profile.type]
- GIVEN a field whose value type differs from its profile
- WHEN field admission runs
- THEN admission fails

### Requirement: Redaction before buffering
r[onix.observability.redaction] Secret, payload, and forbidden fields MUST be removed, denied, or converted to approved non-secret metadata before queue or sink insertion.

#### Scenario: Secret field is removed
r[onix.observability.redaction.secret]
- GIVEN a secret field with an allowed removal projection
- WHEN safe-envelope projection runs
- THEN the secret value is absent from the projected envelope

#### Scenario: Payload becomes bounded metadata
r[onix.observability.redaction.payload]
- GIVEN a payload field with an approved length-and-identity projection
- WHEN safe-envelope projection runs
- THEN only the approved count and BLAKE3 identity remain

#### Scenario: Forbidden field fails
r[onix.observability.redaction.forbidden]
- GIVEN a field classified as forbidden
- WHEN admission runs
- THEN the complete envelope is rejected before buffering

### Requirement: Deterministic cardinality admission
r[onix.observability.cardinality] Cardinality decisions MUST use explicit series, field, active-identity, profile, window, and limit observations.

#### Scenario: Existing series passes
r[onix.observability.cardinality.existing]
- GIVEN an admitted active series and an event within field and byte limits
- WHEN cardinality admission runs
- THEN the event can use that series

#### Scenario: New series exceeds limit
r[onix.observability.cardinality.limit]
- GIVEN an active-series count at the selected limit and a new series identity
- WHEN cardinality admission runs
- THEN the core denies or coalesces the new series according to policy

#### Scenario: Hidden active count fails
r[onix.observability.cardinality.missing]
- GIVEN a profile that requires active-series admission without an active inventory observation
- WHEN admission runs
- THEN the result is unknown and not admitted

### Requirement: Replayable sampling
r[onix.observability.sampling] Sampling decisions MUST bind profile, subject, operation, envelope, seed, and supplied entropy identities.

#### Scenario: Equal inputs sample equally
r[onix.observability.sampling.equal]
- GIVEN equal sampling inputs
- WHEN the core evaluates them twice
- THEN it returns the same sampling decision

#### Scenario: Sampled-out event is visible
r[onix.observability.sampling.out]
- GIVEN an admitted envelope selected out by the profile
- WHEN outcome projection runs
- THEN it records sampled-out rather than exported

#### Scenario: Hidden entropy fails
r[onix.observability.sampling.entropy]
- GIVEN a sampling request without required entropy identity
- WHEN admission runs
- THEN admission fails

### Requirement: Bounded queue and backpressure outcomes
r[onix.observability.backpressure] Queue planning MUST bind event count, byte count, batch count, age, priority, and capacity limits with loss-visible outcomes.

#### Scenario: Available queue accepts
r[onix.observability.backpressure.valid]
- GIVEN an admitted safe envelope within available queue capacity
- WHEN queue planning runs
- THEN the core returns an enqueue plan

#### Scenario: Full queue reports drop
r[onix.observability.backpressure.drop]
- GIVEN a full best-effort queue and a non-coalescible envelope
- WHEN queue planning runs
- THEN the core returns a dropped or backpressured outcome

#### Scenario: Mandatory record blocks
r[onix.observability.backpressure.mandatory]
- GIVEN a full queue for a mandatory evidence-class record
- WHEN queue planning runs
- THEN the core returns a blocking failure rather than best-effort success

### Requirement: Narrow sink ports
r[onix.observability.sink_port] Sinks and exporters MUST accept only admitted safe envelopes and MUST return bounded batch, backpressure, partial, failure, and delivery observations.

#### Scenario: Complete batch export passes
r[onix.observability.sink_port.valid]
- GIVEN an admitted batch and an exporter observation for all batch members
- WHEN delivery classification runs
- THEN it reports exported for those members

#### Scenario: Partial export remains partial
r[onix.observability.sink_port.partial]
- GIVEN an exporter observation for only part of a batch
- WHEN delivery classification runs
- THEN missing members remain delivery-unknown or failed

#### Scenario: Vendor error is translated
r[onix.observability.sink_port.vendor]
- GIVEN a vendor error with unrestricted request data
- WHEN adapter translation runs
- THEN the shell receives one bounded failure class without request data

### Requirement: Explicit delivery semantics
r[onix.observability.delivery_semantics] The component MUST separate admitted, enqueued, exported, exporter-failed, delivery-unknown, and mandatory-record outcomes.

#### Scenario: Best-effort exporter failure is visible
r[onix.observability.delivery_semantics.best_effort]
- GIVEN an exporter failure for best-effort telemetry
- WHEN the shell reports the outcome
- THEN the application can continue while the outcome remains exporter-failed

#### Scenario: Mandatory evidence failure blocks completion
r[onix.observability.delivery_semantics.mandatory]
- GIVEN a required evidence-class record without admitted terminal delivery evidence
- WHEN the consumer evaluates operation completion
- THEN the component returns a blocking result

#### Scenario: Export does not prove storage
r[onix.observability.delivery_semantics.storage]
- GIVEN an exporter success observation
- WHEN receipt projection runs
- THEN it does not claim remote retention or later query availability

### Requirement: OpenMetrics projection adapter
r[onix.observability.openmetrics_adapter] The optional OpenMetrics adapter MUST project only admitted metric envelopes and MUST preserve profile, series, bound, and loss metadata.

#### Scenario: Admitted metric projects
r[onix.observability.openmetrics_adapter.valid]
- GIVEN an admitted metric envelope with supported value and labels
- WHEN projection runs
- THEN it produces a bounded OpenMetrics family observation

#### Scenario: Log envelope fails
r[onix.observability.openmetrics_adapter.variant]
- GIVEN a log or span envelope
- WHEN OpenMetrics projection runs
- THEN projection fails without coercing it to a metric

#### Scenario: Invalid label fails
r[onix.observability.openmetrics_adapter.label]
- GIVEN a label that violates the selected OpenMetrics profile
- WHEN projection runs
- THEN projection fails

### Requirement: Telemetry and evidence separation
r[onix.observability.receipt_boundary] Admission and delivery receipts MUST contain metadata only and MUST NOT replace Valence evidence, Cairn receipts, or product health decisions.

#### Scenario: Receipt contains bounded metadata
r[onix.observability.receipt_boundary.valid]
- GIVEN an admission or delivery outcome
- WHEN receipt projection runs
- THEN it contains identities, counts, limits, loss classes, and exporter outcome metadata only

#### Scenario: Health is not inferred
r[onix.observability.receipt_boundary.health]
- GIVEN admitted metrics or absent metrics
- WHEN receipt projection runs
- THEN it makes no healthy or unhealthy product decision

#### Scenario: Evidence overclaim fails
r[onix.observability.receipt_boundary.overclaim]
- GIVEN a receipt that claims behavioral correctness or release readiness
- WHEN receipt validation runs
- THEN validation fails

### Requirement: Reviewed source inventory
r[onix.observability.source_inventory] The project MUST record exact Animus and Molten source patterns, revisions, licenses, semantic changes, and retained consumer authority.

#### Scenario: Inventory is complete
r[onix.observability.source_inventory.complete]
- GIVEN the implementation and source inventory
- WHEN provenance validation runs
- THEN every imported mechanism maps to one reviewed immutable source

#### Scenario: Missing provenance fails
r[onix.observability.source_inventory.missing]
- GIVEN imported behavior without source and revision metadata
- WHEN provenance validation runs
- THEN validation fails

### Requirement: Adapter conformance
r[onix.observability.conformance] Every stable adapter MUST pass shared positive and negative conformance suites.

#### Scenario: Positive suite passes
r[onix.observability.conformance.positive]
- GIVEN a conforming adapter
- WHEN metric, event, log, span, sampling, batching, and export cases run
- THEN it returns expected bounded observations

#### Scenario: Negative suite passes
r[onix.observability.conformance.negative]
- GIVEN a conforming adapter
- WHEN unknown-field, secret, cardinality, oversized, queue-full, and exporter-failure cases run
- THEN it returns expected denials or loss-visible outcomes

### Requirement: Pure observability core
r[onix.observability.functional_core] Envelope admission, redaction, cardinality, sampling, queue planning, delivery classification, and receipt projection MUST be pure over explicit values.

#### Scenario: Core performs no sink effect
r[onix.observability.functional_core.explicit]
- GIVEN complete envelope, profile, time, entropy, queue, and exporter observations
- WHEN the core evaluates them
- THEN it performs no clock, queue, thread, file, network, credential, persistence, or exporter effect

### Requirement: Immutable source alignment
r[onix.observability.source_revision] Cargo and Nix consumers MUST select the same immutable reviewed observability revision.

#### Scenario: Source identities agree
r[onix.observability.source_revision.agree]
- GIVEN Cargo and Nix source declarations
- WHEN source validation runs
- THEN both select the same full revision

#### Scenario: Local path fails release validation
r[onix.observability.source_revision.local]
- GIVEN a release profile with an ambient sibling path
- WHEN source validation runs
- THEN validation fails

### Requirement: Strict Rust quality gate
r[onix.observability.quality_gate] The Rust project MUST enforce the complete pinned Octet catalog as errors across its workspace, targets, and compatible features.

#### Scenario: Clean source passes
r[onix.observability.quality_gate.valid]
- GIVEN source with passing positive and negative tests, Clippy, and no Octet findings
- WHEN local and Nix gates run
- THEN the quality gate passes

#### Scenario: Octet finding fails
r[onix.observability.quality_gate.finding]
- GIVEN source with one Octet finding
- WHEN the deny-all hook or `nix flake check` runs
- THEN the quality gate fails

#### Scenario: Missing leakage tests fail
r[onix.observability.quality_gate.leakage]
- GIVEN an adapter without secret, payload, and vendor-error leakage cases
- WHEN quality validation runs
- THEN the quality gate fails
