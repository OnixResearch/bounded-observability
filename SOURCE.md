# Immutable source boundary

The reviewed implementation source is Git object:

`9876bad0b64b25aff906bbe1687012cea2a0b80c`

Cargo and Nix consumers must select this full object. Release profiles must reject branch-only, tag-only, floating, or local-path sources.

The repository has no configured publication remote. Therefore, this object is local review evidence and not a stable consumer publication.

Stable publication remains blocked until the repository owner assigns a canonical remote and the required Animus and Molten pilots pass.
