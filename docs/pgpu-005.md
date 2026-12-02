# PGPU-005 acceptance

PGPU-004 PR #4 merged as ec5300bc27e78b88113a0f9fcf0343c253d2da13; exact-head CI run 46771926619 passed at ce71fddbb9466e0ee01bc8b2ec685124f3d2799e.

New evidence required: format, Clippy, host tests and bare-metal compile at exact head. Nine synthetic cases exercise pinned metadata, target mismatch, rollback, size bounds, digest mismatch and backend failure. This is a policy seam, not a signature verifier or hardware loader. Actual firmware admission requires an independently authenticated catalog, a real cryptographic implementation with known-answer tests, a durable rollback policy and separately witnessed device initialization.
