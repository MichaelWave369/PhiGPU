# Operation Silicon Independence

| Phase | Goal | Exit evidence |
| --- | --- | --- |
| PGPU-001 | Read-only PCI candidate discovery | Mock positive/negative tests, no_std target build; actual enumeration remains future work |
| PGPU-002 | BAR metadata and resource bounds | Validated snapshots, checked arithmetic, no destructive BAR sizing |
| PGPU-003 | GPU memory ownership | Checked allocation and lifetime tests |
| PGPU-004 | DMA/IOMMU isolation | Denial, teardown and fault witnesses in an isolated environment |
| PGPU-005 | Firmware verification | Provenance, authentic version admission, fail-closed rejection |
| PGPU-006 | Command queues | Bounded submission, timeout, reset and isolation |
| PGPU-007 | Native compute | Known-answer results at stock clocks on admitted hardware |
| PGPU-008 | Display and graphics | Recovery, scanout and rendering witnesses |
| PGPU-009 | Multi-GPU orchestration | Per-device isolation and deterministic workload accounting |

No phase inherits physical validation from another platform. RTX 3060 and RTX 5070 are possible future test targets, not supported devices. Native PhiKernel integration is gated on a separately reviewed adapter and verified resource ownership. Public documentation and tests must distinguish mock, emulated and physical evidence.

## Foundation versus hardware acceptance

R0.1 implements software models and CPU reference operations for the nine phases. The exit evidence above remains the broader hardware goal; mock and host tests do not satisfy physical acceptance. See [R0.2 hardware gates](r02-hardware-gates.md) for the proposed next cycle.
