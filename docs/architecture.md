# Architecture and trust boundaries

Proposed stack: PhiOS applications -> PhiGPU userspace runtime -> kernel-owned GPU interface -> vendor backend -> hardware.

The R0.1 crate is only a metadata parser and logical resource ledger. It has no kernel binding and no executable device control. PCI enumeration, configuration access, interrupt routing, physical address ownership, and resource lifetimes belong to the host kernel. The reader trait is a test seam, not a security capability: a malicious reader can violate its contract. A trusted future adapter must establish ownership and handle hotplug/identity changes.

Future backends require explicit device and revision admission. Unknown devices are never activated. MMIO mappings must be bounded, aligned, cache-policy-aware and checked for overlap; DMA must be denied until IOMMU isolation, bus-master ownership, teardown and failure recovery are verified. No arbitrary user MMIO or DMA access. No automatic clock increases. Firmware may only be used with appropriate provenance, authenticity checks and redistribution permission.

NVIDIA, AMD and Intel are planned backend families, not supported devices. Study public documentation, Nova, Nouveau, nvdriver and other relevant projects under their respective licenses; no third-party code is copied by this milestone. Do not import proprietary PhiKernel code into this public repository. Integration uses a separately reviewed public interface contract.

## BAR snapshot contract (PGPU-002)

Six raw type-0 BAR DWORDs and six optional externally supplied byte sizes form the input. A zero DWORD with no size denotes an absent slot; a 64-bit BAR consumes its next slot, which cannot have a size. Nonzero bases must be naturally aligned to a power-of-two size. Memory and I/O spaces are distinct, and overlaps within either are rejected. Below-1MiB legacy memory encodings and unassigned BARs are deliberately unsupported. No sizing by writes is allowed. Subranges return numeric metadata only, never a pointer or authority. Validation cannot detect a stale snapshot, an overlap with another device, RAM or firmware, nor prove the device actually owns the supplied range. All such checks remain mandatory in the future kernel adapter.

## Logical memory ownership (PGPU-003)

Each ledger owns an independent logical half-open interval [0, capacity), with a fixed number of allocation records. The first-fit search uses checked end and alignment arithmetic. Slots may be reused, but generations cannot wrap. A distinct caller-supplied nonzero domain is required for each ledger lifetime; reusing a domain across resets defeats cross-instance stale-handle detection. Owner IDs are trusted host identities, not credentials. The host must authenticate requests and serialize access. A returned Range is copyable numeric metadata and can become stale after release; always revalidate the handle before use. Release does not scrub bytes or wait for GPU operations. No physical VRAM allocation, MMIO, DMA, pinning, or hardware access is implemented. A future host adapter must enforce quiescence, revocation, data sanitization, isolation and durable domain uniqueness before reuse of physical memory.
