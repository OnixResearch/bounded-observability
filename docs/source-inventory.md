# Source inventory

This project uses reviewed OnixResearch observability designs as mechanism references. It does not copy a product policy or transfer product authority.

## Animus

- Repository: `git@github.com:OnixResearch/animus.git`
- Reviewed revision: `cb68d861c46cf6974f4348ce5546c80a670109a4`
- License declaration: `MIT OR Apache-2.0`
- Reviewed paths:
  - `crates/animus-adapter-observability/src/lib.rs`
  - `crates/animus-adapters/src/observability.rs`
  - `crates/animus-std-observability/src/lib.rs`
- Used mechanisms: validated metric and log DTOs, safe metadata before sink entry, bounded failure classes, and separate no-op and in-memory sinks.
- Changes in this component: one closed envelope family covers metrics, events, logs, and spans. Profiles also own explicit sensitivity, cardinality, sampling, queue, and delivery bounds.
- Retained Animus authority: runtime event meaning, host sink selection, guarded dispatch, subscriber setup, credentials, and agent evidence remain in Animus.

## Molten

- Repository: `git@github.com:brittonr/aspen.git`
- Reviewed revision: `0ccb4026313361aa58dd937aeedcd37ffa4b409d`
- License declaration: `AGPL-3.0-or-later`
- Owner grant: the user authorized reuse of OnixResearch-owned source patterns. No third-party or contributor-owned source was copied.
- Reviewed paths:
  - `crates/molten-core/src/fabric_observability/model.rs`
  - `crates/molten-core/src/fabric_observability/validation.rs`
  - `crates/molten-core/src/fabric_observability/aggregation.rs`
  - `crates/molten-core/src/fabric_observability/adapter.rs`
  - `src/fabric_observability/canonical.rs`
  - `src/fabric_observability/export.rs`
  - `src/fabric_observability/tests.rs`
- Used mechanisms: explicit observation bounds, label redaction, series aggregation, bounded adapter outcomes, OpenMetrics rendering, and exporter-failure tests.
- Changes in this component: redaction occurs before a safe envelope can exist. Cardinality and sampling use supplied identities. OpenMetrics receives only the safe-envelope type.
- Retained Molten authority: metric meaning, fabric health, readiness, alerting, exporter credentials, storage, integrity scans, and release policy remain in Molten.

## Imported scope and non-claims

No source file was copied verbatim. The implementation re-expresses the reviewed mechanisms behind a product-neutral contract.

The source inventory does not prove semantic equivalence with Animus or Molten. It does not prove event truth, health, exporter delivery, remote retention, evidence validity, or release readiness.
