## Phase 1: Contract binding

- [x] [serial] Bind every observability retention bound to an explicit supplied value with no implicit default. r[onix.observability.retention.explicit]
- [x] [serial] Implement watermark-hysteresis trim plans from explicit high and low watermarks. r[onix.observability.retention.watermark]
- [x] [serial] Document the reviewed reference source and its immutable revision in repo docs. r[onix.observability.retention.reference]

## Phase 2: Release discipline

- [x] [depends:onix.observability.retention.explicit] Execute payload drops strictly after the synchronization boundary. r[onix.observability.retention.deferral]
- [x] [serial] Route trimming through the reviewed hysteresis rule with no implicit fallback. r[onix.observability.retention.watermark]

## Phase 3: Fixtures and evidence

- [x] [parallel] Add positive fixtures for in-bounds retention, watermark hysteresis, and deferred-release ordering. r[onix.observability.retention.verification]
- [x] [parallel] Add negative and boundary fixtures for missing bounds, reversed watermarks, zero capacity, and boundary over-claims. r[onix.observability.retention.verification]
- [x] [serial] Run workspace, Clippy, formatting, Cairn, and Nix checks, then record evidence. r[onix.observability.retention.verification]
