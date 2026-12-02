# H01 scoped physical review worksheet

Status: REVIEW_PENDING. This is a blank decision worksheet, not an attestation.

The proposed initial scope is read-only NVIDIA RTX 5070 display identity observation on Windows, not device activation, resource ownership, or full PCI enumeration. Intel identity is observed but independent PCI ID/revision corroboration is incomplete. Both device revisions are collector-reported, not independently confirmed. NVIDIA-SMI corroborates the six comparable identity/location fields, not revision.

## Completed evidence
- Two operator-reported successful captures and clean collector checkout at 674f229edc7acfd5da130cf873d58b85609ce9dd.
- Original bytes independently compared, SHA-256 recomputed and pinned intake executed.
- NVIDIA identity and location corroborated by NVIDIA-SMI; Windows CIM names corroborate both display adapters.
- No raw host identifiers published.

## Required review
- Independent reviewer: pending.
- Physical host provenance and capture date: pending independent confirmation.
- Confirm capture execution context and isolation appropriate for read-only observation; do not claim a daily-use workstation is an isolated destructive-test host.
- Confirm relevant PCI hardware IDs and revisions using an independent read-only inventory or documented observation method. Record source limitations; Windows Device Manager is a second view of OS metadata, not a direct hardware attestation.
- Verify the actual accepted scope and limitations; an independent reviewer may accept a narrower scope or defer.
- Record reviewer identity or agreed review reference, date, exact evidence revision, decision, and rationale. Do not expose serials or instance paths.

Decision: PENDING. Hardware verified: false. H02 admitted: false.

H02 is separately gated on kernel-owned resource provenance, exclusions and ownership. No driver replacement, mapping, firmware or device control is authorized by this worksheet.
