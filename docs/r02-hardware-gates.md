# R0.2 proposal: from reference models to hardware

R0.1 is not an installable driver. All nine phases represent software contracts or CPU references, not completion of their physical acceptance criteria. R0.2 begins only after the R0.1 exact-head CI and review are complete.

| Gate | Required witness |
| --- | --- |
| H01 | Reproducible read-only PCI inventory on an isolated host; actual device IDs and revision; no config writes |
| H02 | Independently validated kernel-owned resource snapshot, address-space exclusions and ownership |
| H03 | QEMU device/transport experiment with mapping teardown, negative access and reset witnesses |
| H04 | IOMMU group isolation, pinned lifetime, invalidation and fault containment; no bus mastering before approval |
| H05 | Authenticated firmware catalog, real cryptographic known answers, persistent rollback policy and licensing review |
| H06 | Reviewed vendor-specific initialization and command protocol with stock-clock policy and bounded reset |
| H07 | Known-answer physical compute, numerical conformance and independent comparison |
| H08 | Safe display mode-setting, scanout and recovery on an isolated test system |
| H09 | Physical multi-device isolation, accounting and independent fault recovery |

Choose a documented, recoverable target after inventory; RTX 3060 and RTX 5070 are candidates only. Do not replace a daily-use display driver. Preserve existing drivers and establish a recovery path. No proprietary PhiKernel code or firmware redistribution without approval. Each gate requires separate exact-revision evidence, and no later gate can inherit an earlier mock result as hardware proof.

H01 implementation has begun with a Linux read-only identity collector and fixture tests. See [H01 procedure](h01-inventory.md). Physical witness remains pending; H02 is not admitted.

H01-B extends identity observation to Windows PnP; see [Windows procedure](h01-windows-inventory.md). Physical acceptance remains pending.

H01-C adds offline evidence intake, not physical acceptance. See [review procedure](h01-evidence-intake.md). H02 remains gated.

H01-D: first Windows operator-reported live observations are documented in [First Contact](h01-first-contact.md). NVIDIA identity/location corroboration is recorded; matching original capture hashes and successful exit checks are operator-reported; original-byte verification and independent review remain pending. H02 remains gated.

H01-D original capture bytes have now been independently compared and hashed; the pinned H01-C validator passed and emitted REVIEW_PENDING. This verifies report integrity and schema, not physical provenance, capture independence or hardware admission. H02 remains gated.
