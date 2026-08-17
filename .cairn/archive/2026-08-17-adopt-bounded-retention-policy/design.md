## Goals

- Bind observability retention decisions to the reviewed contract.
- Make every retention bound explicit.
- Use watermark hysteresis for trimming, never implicit defaults.
- Defer payload drops until after the synchronization boundary.

## Adopted contract

The retention decisions follow `bounded-cache-core`:

- explicit capacity with no implicit default;
- an explicit promotion threshold where 0 means strict LRU and 100 means FIFO;
- explicit high and low watermarks with hysteresis;
- deterministic trim plans over supplied active counts;
- deferred release ordering for dropped payloads.

## Where it applies

The contract binds the retention decisions of metric, event, log, and span
envelope retention stores in this repository. It does not bind transport,
sampling, or redaction semantics, which stay repo-owned.

## Verification

Positive coverage includes in-bounds retention, watermark hysteresis, and
deferred-release ordering.

Negative coverage includes missing explicit bounds, reversed watermarks, and
boundary over-claims.

Boundary coverage includes zero capacity, threshold 0 and 100, and high and
low watermark equality.
