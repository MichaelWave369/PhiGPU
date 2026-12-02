# H01-B: Windows read-only PCI display inventory

PR #10 merged as 976dc2041b1e0f4d69d8426dc7db6eb92d60f0e8; exact-head CI run 46808155953 passed. H01-B adds Windows PowerShell 5.1 collection and offline fixtures. Physical evidence remains pending.

Run from a reviewed checkout on an isolated Windows host:

```powershell
powershell.exe -NoProfile -File .\scripts\windows_pci_inventory.ps1
```

Do not elevate, bypass execution policy, install drivers, unbind devices or change device state. If script execution is blocked, stop and review the host policy. Record the exact revision, exit status, PowerShell and OS version, and whether the environment is physical or virtual. Compare independently with Device Manager or another trusted inventory. Review the JSON before sharing. Repeat independently.

The collector enumerates present PnP Display-class PCI instances, parses vendor/device/subsystem/revision, and reads DEVPKEY_Device_BusNumber and DEVPKEY_Device_Address. PCI address high word denotes device and low word function. Segment is intentionally unknown; the output cannot be treated as a globally unique BDF. The tool rejects unsupported bus values or missing identity properties rather than guessing. This is Windows setup-class coverage, not identical to Linux PCI base-class coverage. Non-display accelerators and non-PCI adapters are excluded. Full instance IDs are used only in memory to compare two snapshots and are not exported; public duplicates are preserved. Provider failures produce a generic error and no report. Matching snapshots do not establish physical provenance or exclude intervening hotplug.

References:
- https://learn.microsoft.com/en-us/powershell/module/pnpdevice/get-pnpdevice
- https://learn.microsoft.com/en-us/powershell/module/pnpdevice/get-pnpdeviceproperty
- https://learn.microsoft.com/en-us/windows-hardware/drivers/install/devpkey-device-address
- https://learn.microsoft.com/en-us/windows-hardware/drivers/ddi/wdm/ns-wdm-_device_capabilities
- https://learn.microsoft.com/en-us/windows-hardware/drivers/pci/obtaining-pci-segment-values

CI exercises fixtures only, not live PnP collection. No configuration-space access, driver changes, firmware loading or device admission. H02 remains gated on independent physical evidence and review.

Windows fixture CI passed at PR #11 head f6de98376650c2445b8c7e1aa1f16e6075f53e36 (run 46810365696). Live collection remains unverified. See [H01-C](h01-evidence-intake.md) for intake.
