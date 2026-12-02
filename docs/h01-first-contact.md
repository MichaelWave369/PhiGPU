# H01-D: First Contact (review pending)

Operator-supplied Windows console transcripts report two matching runs of the H01 collector on December 1, 2026, at clean checkout 674f229edc7acfd5da130cf873d58b85609ce9dd. This document records the supplied observation, not an authenticated capture or independent physical witness. See [normalized transcript observation](../evidence/h01/windows-first-contact.json).

| Device | Vendor | Device | Subsystem | Revision | Bus:slot.function |
| --- | --- | --- | --- | --- | --- |
| Intel graphics | 8086 | 7d67 | 7d671849 | 06 | 00:02.0 |
| NVIDIA GeForce RTX 5070 | 10de | 2f04 | 176419da | a1 | 02:00.0 |

Both collector reports leave PCI segment unknown. NVIDIA-SMI separately reports 00000000:02:00.0, combined device/vendor 0x2F0410DE, subsystem 0x176419DA, driver 610.88, and the RTX 5070 name. The six comparable vendor, device, subsystem, bus, slot and function fields match. NVIDIA-SMI did not report revision in this query. Its segment value is retained only as corroboration and does not change collector output.

Windows CIM reports Intel(R) Graphics, NVIDIA GeForce RTX 5070 and Virtual Desktop Monitor. CIM names and driver versions corroborate presence, not Intel PCI identity or revision. The virtual monitor is not present in the collector's PCI candidate list. No inference of actual PCI segment for Intel is made.

Operator reports Windows version 10.0.26200.0, PowerShell 5.1.26100.9818 and empty git status --porcelain output. No original capture files or exit-code records supplied. No independent reviewer has attested physical provenance or isolation of the test host. The JSON is a normalized transcription, NOT output of h01_evidence.py and NOT a byte-for-byte capture. Original capture hashes must not be fabricated.

## Remaining acceptance gates

- Collect two separate original report files, check exit status, preserve exact bytes and run H01-C intake.
- Confirm physical host provenance, isolation appropriate to H01, exact revision and independent review; record any coverage limits.
- Confirm Intel identity and revisions using an independent read-only source if those fields are included in accepted scope.
- Record explicit scoped review decision; no automatic H02 admission.

No host identifiers, serials or instance IDs are retained. No device control, firmware loading, BAR access, or driver modification is authorized. H01 remains REVIEW_PENDING and H02 remains gated.
