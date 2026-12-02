#!/usr/bin/env python3
"""Read-only Linux PCI identity inventory. No driver or hardware admission."""

import json
import re
import sys
from pathlib import Path

SYSFS = Path("/sys/bus/pci/devices")
MAX_DEVICES = 4096
BDF = re.compile(r"[0-9a-f]{4}:[0-9a-f]{2}:[01][0-9a-f]\.[0-7]")
FIELDS = (("vendor", 4), ("device", 4), ("class", 6), ("revision", 2))


class InventoryError(Exception):
    """Incomplete, invalid, or unstable inventory."""


def read_field(directory, name, width):
    # Only the four kernel-exported identity attributes are read.
    with (directory / name).open("r", encoding="ascii") as stream:
        raw = stream.read(65)
    if len(raw) > 64 or not re.fullmatch(
        r"0x[0-9a-fA-F]{" + str(width) + r"}", raw.strip()
    ):
        raise InventoryError(f"invalid {name} for {directory.name}")
    return int(raw.strip(), 16)


def snapshot(root):
    entries = []
    for entry in root.iterdir():
        if len(entries) >= MAX_DEVICES:
            raise InventoryError("PCI device count exceeds limit")
        if not BDF.fullmatch(entry.name):
            raise InventoryError("invalid PCI function name")
        entries.append(entry)
    records = []
    for entry in sorted(entries, key=lambda item: item.name):
        values = {name: read_field(entry, name, width) for name, width in FIELDS}
        if values["vendor"] in (0, 0xFFFF) or values["device"] == 0xFFFF:
            raise InventoryError(f"invalid PCI identity for {entry.name}")
        if values["class"] == 0xFFFFFF:
            raise InventoryError(f"invalid PCI class for {entry.name}")
        records.append({
            "bdf": entry.name,
            "vendor": f"0x{values['vendor']:04x}",
            "device": f"0x{values['device']:04x}",
            "class": f"0x{values['class']:06x}",
            "revision": f"0x{values['revision']:02x}",
        })
    return records


def inventory(root):
    first = snapshot(root)
    second = snapshot(root)
    if first != second:
        raise InventoryError("PCI identity snapshot changed between reads")
    return {
        "schema": "phigpu.pci-inventory.v1",
        "source": "linux-sysfs-identity",
        "hardware_verified": False,
        "total_pci_functions": len(first),
        "display_candidates": [
            record for record in first if record["class"].startswith("0x03")
        ],
    }


def main():
    if len(sys.argv) != 1:
        print("usage: python3 scripts/pci_inventory.py", file=sys.stderr)
        return 2
    if not sys.platform.startswith("linux"):
        print("Linux sysfs is required; no inventory produced", file=sys.stderr)
        return 2
    try:
        report = inventory(SYSFS)
    except (OSError, UnicodeError, InventoryError) as error:
        print(f"inventory failed: {error}", file=sys.stderr)
        return 1
    print(json.dumps(report, indent=2, sort_keys=True))
    return 0


if __name__ == "__main__":
    sys.exit(main())
