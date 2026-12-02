# PhiGPU

**Operation Silicon Independence** | R0.1 software checkpoint | R0.2 H01 in development

PhiGPU is an experimental vendor-neutral GPU subsystem intended for future integration with PhiKernel and PhiOS. The goal is independently auditable graphics and compute access, not a claim of compatibility with current GPU drivers or CUDA.

## Current milestone: H01 read-only inventory

A dependency-free, allocation-free, `no_std` Rust library for GPU subsystem models and CPU compute and graphics references. It accepts a caller-supplied PCI configuration reader and classifies NVIDIA, AMD, Intel and other display-class devices. A candidate is not proof of a GPU or support for it. No device control implementation is shipped. H01 collectors read OS-exported PCI identity metadata only.

- No unsafe code, MMIO, firmware loading, bus mastering, DMA, clock changes, or hardware execution.
- Transport errors and malformed IDs fail closed.
- No imported vendor or PhiKernel implementation code.
- Linux and Windows read-only inventory collectors are provided; native-kernel integration is future work. Do not install this as a driver.

PGPU-002 adds offline validation of caller-supplied PCI type-0 BAR snapshots: 32/64-bit memory, I/O resource metadata, size and alignment checks, overlap rejection and bounded subranges. This is not MMIO mapping, resource reservation, or driver admission. The host must independently establish resource provenance and freshness.

PGPU-003 adds a fixed-capacity logical memory ledger with aligned first-fit allocation, owner checks, non-wrapping generation handles, domain checks, bounded subranges and release. It does not allocate or erase physical VRAM, establish DMA mappings, or authenticate callers. The trusted host must supply unique ledger domains and authenticated owner identities.

PGPU-004 adds a synthetic DMA mapping lifecycle: page-aligned, owner-checked ranges, requester-bound aperture checks, explicit device access direction, and quarantine on ambiguous backend failures. A mock acknowledgement is not IOMMU isolation evidence. No real DMA, pinning, bus mastering or device control is implemented.

PGPU-005 adds offline firmware admission against an externally authenticated catalog pin: exact vendor, device and revision, pinned version and size, minimum-version policy and SHA-256 digest comparison through a trusted host adapter. No cryptographic implementation, real catalog, firmware blob, signature validation, persistent rollback counter or physical loading is included. Mock digest tests demonstrate policy behavior only.

PGPU-006 adds a bounded synthetic FIFO command scheduler with unique lifetime tickets, owner-checked completion collection, absolute deadlines, deterministic ordering, fault quarantine and explicit model recovery. Work identifiers are opaque integers, not native GPU commands. No hardware execution, resource pinning or preemption is implemented.

PGPU-007 adds actual CPU reference arithmetic: vector addition, scalar multiplication, dot products and row-major matrix multiplication with i32 inputs, exact widened accumulation, checked i64 outputs, a fixed operation budget and unchanged output on validation/overflow errors. A synthetic scheduler witness demonstrates dispatch and completion; no GPU instructions or physical compute are enabled.

PGPU-008 adds a bounded CPU software framebuffer over caller-owned bytes, RGBA8/BGRA8 channel ordering, checked dimensions and stride, pixel reads, clear and rectangle fill, and cross-surface copying with format conversion. Invalid operations leave output unchanged; row padding is preserved. The reference has a 16 MiB surface limit, strict rectangle bounds and overwrite semantics, not blending. No scanout, display mode setting, GPU acceleration or physical framebuffer mapping is included.

PGPU-009 adds logical multi-device orchestration: distinct requester and queue-domain metadata, capability and work-limit filtering, deterministic least-outstanding selection, per-device record accounting, fault/timeout quarantine, and explicit per-device recovery without automatic replay. It reuses the PGPU-006 queue. The nine R0.1 software foundations are now represented; hardware acceptance remains separate. No physical multi-GPU execution, peer DMA or real device isolation is included.

## R0.2 H01: PCI identity inventory

On an isolated Linux test host, from the repository root, run:

```sh
python3 scripts/pci_inventory.py
```

The tool reads only kernel-exported identity attributes, compares two snapshots, and emits JSON containing display-class candidates. No configuration-space writes, raw config reads, driver binding changes, or device initialization. The output is an observation, not verified physical evidence. See [H01 procedure](docs/h01-inventory.md) and [R0.1 checkpoint](docs/r01-checkpoint.md).

On an isolated Windows test host, run from Windows PowerShell 5.1 at the repository root:

```powershell
powershell.exe -NoProfile -File .\scripts\windows_pci_inventory.ps1
```

The Windows collector reports present PCI-enumerated Display-class devices using PnP identity and bus/address properties. PCI segment is unknown, full instance IDs are never exported, and results are not physical verification. See [Windows procedure](docs/h01-windows-inventory.md).

## H01-C: Evidence intake

Two independently collected JSON reports may be checked offline with the standard-library Python intake tool. It checks schema, identity fields, repeatability, input limits and capture hashes; output is always REVIEW_PENDING. It never grants hardware admission. See [evidence intake procedure](docs/h01-evidence-intake.md).

## Verification

```sh
python3 -m unittest discover -s tests -p 'test_*.py' -v
cargo test --locked
cargo check --locked --target x86_64-unknown-none
```

Host tests exercise synthetic PCI records, memory bookkeeping, DMA lifecycle transitions, firmware admission policy, command scheduling, exact CPU reference arithmetic, software rendering and logical fleet orchestration. They do not demonstrate physical GPU compatibility. The bare-metal target check only demonstrates compilation for that target.

See [architecture](docs/architecture.md), [roadmap](docs/roadmap.md) and [evidence policy](docs/evidence.md).

MIT licensed. Correctness before performance; stock clocks before tuning.
