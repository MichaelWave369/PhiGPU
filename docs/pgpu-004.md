# PGPU-004 acceptance

PGPU-003 PR #3 merged as 5d039e36d3b9ec39b935833cb35e5012b04fd361; exact-head CI run 46758829806 passed at 8c0225e807fda848a3054bb256767d40309ce65c.

New evidence: host fmt, Clippy, all tests and bare-metal compile at the exact PR head. Nine mock tests cover denied access, alignment, aperture overflow, requester and permissions metadata, release denial, revoke, failed install/revoke, and failed/retried recovery. No emulation or physical isolation evidence is claimed. Actual DMA remains prohibited pending a separate kernel integration gate with real IOMMU fault, teardown and isolation witnesses.
