# H01-D: First Contact (review pending)

Operator-supplied Windows console transcripts report two matching runs of the H01 collector on December 1, 2026, at clean checkout 674f229edc7acfd5da130cf873d58b85609ce9dd. This document records the supplied observation, not an authenticated capture or independent physical witness. See [normalized transcript observation](../evidence/h01/windows-first-contact.json).

| Device | Vendor | Device | Subsystem | Revision | Bus:slot.function |
| --- | --- | --- | --- | --- | --- |
| Intel graphics | 8086 | 7d67 | 7d671849 | 06 | 00:02.0 |
| NVIDIA GeForce RTX 5070 | 10de | 2f04 | 176419da | a1 | 02:00.0 |

Both collector reports leave PCI segment unknown. NVIDIA-SMI separately reports 00000000:02:00.0, combined device/vendor 0x2F0410DE, subsystem 0x176419DA, driver 610.88, and the RTX 5070 name. The six comparable vendor, device, subsystem, bus, slot and function fields match. NVIDIA-SMI did not report revision in this query. Its segment value is retained only as corroboration and does not change collector output.

Windows CIM reports Intel(R) Graphics, NVIDIA GeForce RTX 5070 and Virtual Desktop Monitor. CIM names and driver versions corroborate presence, not Intel PCI identity or revision. The virtual monitor is not present in the collector's PCI candidate list. No inference of actual PCI segment for Intel is made.

Operator reports Windows version 10.0.26200.0, PowerShell 5.1.26100.9818 and empty git status --porcelain output. A subsequent operator console transcript reports both original-file captures passed the exit-code checks and both Get-FileHash SHA256 results were `47992a753468ef929e4db2a9b13b7a5e67eced12f54fc78a64c22d5d4623bb38`. Both original files were supplied and independently rechecked. Each is 2,528 bytes, UTF-16 LE with BOM and CRLF; they are byte-identical and independently recomputed SHA-256 matches the reported digest. The H01-C validator was executed successfully against both original files using a local source copy whose Git blob hash (279af31d2383dc43eb3078e70479783e67ac5abc; 5,673 bytes) matches the pinned repository tree. See [actual intake output](../evidence/h01/windows-first-contact-intake.json). The originals remain off-repository. No independent reviewer has attested physical provenance or isolation of the test host. The JSON is a normalized transcription, NOT output of h01_evidence.py and NOT a byte-for-byte capture. Original capture hashes must not be fabricated.

## Remaining acceptance gates

- Original byte comparison, independent hash recomputation and pinned H01-C intake are complete. Successful exit checks remain operator-reported. Retain originals for review.
- Confirm physical host provenance, isolation appropriate to H01, exact revision and independent review; record any coverage limits.
- Confirm Intel identity and revisions using an independent read-only source if those fields are included in accepted scope.
- Record explicit scoped review decision; no automatic H02 admission.

No host identifiers, serials or instance IDs are retained. No device control, firmware loading, BAR access, or driver modification is authorized. H01 remains REVIEW_PENDING and H02 remains gated.

## Reconciliation

PR #13 merged at 519d6d0f5cfe88e594c68c144158c7efdcccd3f4 from head 2d3d6d3e672fe49e7bcdf45c0837c1b5ed439312; exact-head CI run 46814978821 passed. That merged tree contained only the earlier transcript record, so this follow-up records the newly repeated local validation. No physical provenance or admission is inferred from the file checks.
