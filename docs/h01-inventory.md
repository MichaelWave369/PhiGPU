# H01 read-only PCI inventory

Status: Linux fixture CI passed at PR #10 head b2653bb34b6592ccdc0fb1aacc3e702952d9c90f (run 46808155953). Physical witness not collected.

The standard-library Python tool reads Linux sysfs vendor, device, class and revision attributes for each PCI function. It compares two complete identity snapshots and publishes only display-class candidates (PCI base class 0x03) plus the total function count. Other accelerator classes are intentionally outside this first inventory. It does not open config, resource, enable, reset or ROM attributes, require root, invoke external utilities or write any device state. Two matching observations cannot exclude hotplug between reads or establish physical provenance.

## Witness procedure

1. Use an isolated Linux host with existing drivers unchanged. Do not unbind devices, replace drivers, change clocks or elevate privileges. Record whether the environment is physical, virtual or containerized, and the exact tested commit.
2. Run from the repository root: `python3 scripts/pci_inventory.py`. Capture exit status and JSON. Repeat independently; compare reports and investigate discrepancies. A failed run is not evidence.
3. Compare IDs/revisions with an independent trusted inventory such as the host's existing device inventory. Record discrepancies and the PCI class coverage limit.
4. Record OS/kernel version, Python version, hardware provenance and reviewer. Do not include machine serial numbers or unrelated personal data. Review before adding a witness to the public repository.
5. A valid report alone does not authorize access. H01 acceptance requires independent physical provenance and review. Empty/virtual-only results are not physical GPU witnesses.

The report always sets hardware_verified to false. Fixtures and hosted CI are HOST_TESTED only; no real device inventory is claimed from those fixtures. Windows PnP collection is documented separately in [H01-B](h01-windows-inventory.md); kernel transport integration is future work.
