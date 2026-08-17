# Architecture and claim boundary

## Functional core

`bounded-observability-core` receives all profile, envelope, time, entropy, active-series, queue, and exporter observations as values.

The core owns:

- closed metric, event, log, and span envelope shape;
- field type, sensitivity, projection, and byte admission;
- BLAKE3 identities over length-framed safe values;
- deterministic cardinality and sampling decisions;
- bounded queue plans and loss-visible outcomes;
- partial, failed, and unknown delivery classification;
- metadata-only receipt projection.

The core reads no clock, queue, thread, file, network, credential, exporter, environment, or persistence state.

## Imperative shell

`bounded-observability` defines narrow clock, queue, sink, and exporter ports. The no-op and in-memory adapters accept only `SafeEnvelope` values.

Consumer shells own:

- current time and entropy acquisition;
- complete active-series observations;
- queue synchronization and worker lifecycle;
- exporter credentials, transport, retries, and persistence;
- product event meaning, health policy, alerts, and evidence decisions.

## OpenMetrics adapter

`bounded-observability-openmetrics` accepts only an admitted metric envelope. It rejects other variants and invalid label names.

Projection metadata retains the profile, envelope, series, field bound, byte bound, and redaction count. Export success does not prove remote storage.

## Conformance

`bounded-observability-conformance` runs positive and negative cases for all envelope kinds, redaction, sampling, capacity, OpenMetrics, exporter failure, delivery uncertainty, and receipt overclaims.

## Claims

An admitted envelope satisfies the selected checked shape, field type, sensitivity projection, byte limits, cardinality observation, and sampling policy.

The component does not prove:

- the event occurred;
- a metric is correct;
- a product is healthy or unhealthy;
- an exporter retained data;
- an alert is correct;
- a receipt is Valence evidence or a Cairn release receipt;
- all secrets are absent from fields that a consumer incorrectly classified as public.
