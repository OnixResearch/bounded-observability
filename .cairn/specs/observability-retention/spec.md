# Observability Retention Specification

## Purpose

Defines the `observability-retention` capability.

## Requirements

### Requirement: Every bound is explicit

r[onix.observability.retention.explicit] Bounded Observability MUST accept every retention bound as an explicit supplied value. It MUST NOT assume an implicit default capacity, promotion threshold, or watermark.

#### Scenario: Operator supplies explicit retention bounds

r[onix.observability.retention.explicit.configured]
- GIVEN an operator supplies an explicit capacity, threshold, and watermarks
- WHEN a retention store is built
- THEN every bound MUST be applied exactly
- AND no implicit default MUST be assumed

#### Scenario: A bound is omitted

r[onix.observability.retention.explicit.missing]
- GIVEN a retention store is built without an explicit bound
- WHEN the contract check runs
- THEN the build MUST fail with a bounded diagnostic

### Requirement: Watermark hysteresis

r[onix.observability.retention.watermark] Trim plans MUST follow the reviewed hysteresis rule: trim above the high watermark and stop at or below the low watermark. The rule MUST read no clock, memory, or scheduler state.

#### Scenario: Active count above the high watermark

r[onix.observability.retention.watermark.above]
- GIVEN an active count above the high watermark
- WHEN the trim decision runs
- THEN a trim plan MUST be produced
- AND trimming MUST stop at or below the low watermark

#### Scenario: Active count below the high watermark

r[onix.observability.retention.watermark.below]
- GIVEN an active count at or below the high watermark
- WHEN the trim decision runs
- THEN the plan MUST trim nothing

### Requirement: Deferred release ordering

r[onix.observability.retention.deferral] Payload drops MUST run strictly after the synchronization boundary. User destructors MUST NOT run inside the boundary.

#### Scenario: Envelope evicted under contention

r[onix.observability.retention.deferral.evicted]
- GIVEN an envelope is evicted while other threads wait
- WHEN the release plan executes
- THEN the guard MUST be released first
- AND the envelope MUST drop only after release

### Requirement: Reviewed reference recorded

r[onix.observability.retention.reference] The reviewed contract source and its immutable revision MUST be recorded in repo docs as a bounded reference. The repo MUST NOT claim parity with the reference implementation.

#### Scenario: Documentation omits the reference

r[onix.observability.retention.reference.recorded]
- GIVEN repo docs do not record the contract source and immutable revision
- WHEN the documentation check runs
- THEN the check MUST fail
- AND the recorded reference MUST carry no parity claim

### Requirement: Fixture coverage

r[onix.observability.retention.verification] Positive, negative, and boundary fixtures MUST cover every adopted retention decision.

#### Scenario: Complete focused matrix passes

r[onix.observability.retention.verification.matrix]
- GIVEN decisions, fixtures, documentation, and dependency evidence are complete
- WHEN focused workspace, Clippy, Cairn, and Nix verification runs
- THEN in-bounds inputs MUST behave as declared
- AND every missing-bound, reversed-watermark, boundary, or over-claim input MUST fail as declared
