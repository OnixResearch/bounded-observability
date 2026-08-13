# Agent Notes

- Keep the component product-neutral. Metric meaning, health policy, alerting, evidence, and exporter credentials stay in consumers.
- Preserve a pure deterministic admission core and thin sink or exporter shells.
- Apply redaction and cardinality admission before data enters a sink.
- Keep secrets, bearer values, prompts, responses, and unrestricted payloads outside safe envelopes and receipts.
- Make every field, series, queue, sample, batch, and drop bound explicit.
- Add positive and negative tests together, including exporter failure and backpressure cases.
- Use named constants for every nontrivial numeric value.
- Prefer typed Nickel for human-authored profiles and contracts.
- Pin cross-repository dependencies to immutable published revisions.
- Apply the full pinned Octet error gate when Rust implementation starts.
- Use native `.cairn/` lifecycle packages and validate every changed package.
- Do not push unless the user explicitly requests it.
