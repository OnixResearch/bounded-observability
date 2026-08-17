## Why

Bounded Observability owns bounded retention of metric and event envelopes. Its existing eviction and trimming choices are repo-specific. The stack now owns a reviewed product-neutral retention-policy contract in `bounded-cache-core`: explicit bounds, watermark hysteresis, and deferred-drop ordering.

Adopting that contract as a bounded reference keeps one reviewed policy across the stack. It does not import the component. It binds the observability retention shape to the reviewed contract.

## What Changes

- Adopt the `bounded-cache` retention-policy contract as a bounded reference for observability retention decisions.
- Make every retention bound explicit: capacity, promotion threshold, and watermarks.
- Route watermark-trimming plans through the reviewed hysteresis rule and deferred-drop ordering.
- Record the reference source and its immutable revision in repo docs.
- Add positive, negative, and boundary fixtures for every adopted decision.

## Impact

- **Files**: retention-policy adoption module, fixtures, docs, and this lifecycle package.
- **Testing**: workspace tests, Clippy, formatting, Cairn validation and gates, and Nix checks.

## Dependencies

New sibling component: `bounded-cache` (consumed by an exact published Git revision once available; retained as a policy reference until then).

## Non-goals

- Do not import the `bounded-cache` shell into this repository now.
- Do not duplicate the whole component.
- Do not claim parity with the reference implementation.
- Do not add implicit default bounds.
