"""Offline fixtures only; these tests never access physical PCI hardware."""

import sys
import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "scripts"))
import pci_inventory as pci


class InventoryTests(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.addCleanup(self.temp.cleanup)
        self.root = Path(self.temp.name)

    def device(self, bdf="0000:01:00.0", **overrides):
        entry = self.root / bdf
        entry.mkdir()
        values = {
            "vendor": "0x10de",
            "device": "0x1234",
            "class": "0x030000",
            "revision": "0xa1",
        }
        values.update(overrides)
        for name, value in values.items():
            (entry / name).write_text(value + "\n", encoding="ascii")
        return entry

    def test_display_identity_and_filter(self):
        self.device("0000:02:00.0", **{"class": "0x020000"})
        self.device()
        report = pci.inventory(self.root)
        self.assertFalse(report["hardware_verified"])
        self.assertEqual(report["total_pci_functions"], 2)
        self.assertEqual(report["display_candidates"], [{
            "bdf": "0000:01:00.0",
            "vendor": "0x10de",
            "device": "0x1234",
            "class": "0x030000",
            "revision": "0xa1",
        }])

    def test_deterministic_order_and_repeatability(self):
        self.device("0001:02:00.0", vendor="0x1002")
        self.device("0000:02:00.1", vendor="0x8086")
        a = pci.inventory(self.root)
        self.assertEqual(a, pci.inventory(self.root))
        self.assertEqual(
            [r["bdf"] for r in a["display_candidates"]],
            ["0000:02:00.1", "0001:02:00.0"],
        )

    def test_empty_inventory_not_hardware_evidence(self):
        report = pci.inventory(self.root)
        self.assertEqual(report["total_pci_functions"], 0)
        self.assertEqual(report["display_candidates"], [])
        self.assertFalse(report["hardware_verified"])

    def test_missing_attribute_fails(self):
        entry = self.device()
        (entry / "revision").unlink()
        with self.assertRaises(OSError):
            pci.inventory(self.root)

    def test_invalid_identity_fails(self):
        self.device(vendor="0xffff")
        with self.assertRaises(pci.InventoryError):
            pci.inventory(self.root)

    def test_invalid_class_fails(self):
        self.device(**{"class": "0xffffff"})
        with self.assertRaises(pci.InventoryError):
            pci.inventory(self.root)

    def test_invalid_bdf_fails(self):
        self.device("0000:01:20.0")
        with self.assertRaises(pci.InventoryError):
            pci.inventory(self.root)

    def test_malformed_and_oversized_fields_fail(self):
        entry = self.device()
        for value in ["0x123", "0x12zz", "0x1234" + " " * 70]:
            with self.subTest(value=value):
                (entry / "device").write_text(value, encoding="ascii")
                with self.assertRaises(pci.InventoryError):
                    pci.inventory(self.root)

    def test_unstable_snapshot_fails(self):
        with patch.object(pci, "snapshot", side_effect=[[], [{"bdf": "changed"}]]):
            with self.assertRaises(pci.InventoryError):
                pci.inventory(self.root)

    def test_device_limit_fails(self):
        self.device()
        self.device("0000:02:00.0")
        with patch.object(pci, "MAX_DEVICES", 1):
            with self.assertRaises(pci.InventoryError):
                pci.inventory(self.root)

    def test_does_not_read_config_or_resources(self):
        entry = self.device()
        # A directory instead of a readable file would fail if opened.
        for name in ["config", "resource", "enable", "reset", "rom"]:
            (entry / name).mkdir()
        self.assertEqual(len(pci.inventory(self.root)["display_candidates"]), 1)


if __name__ == "__main__":
    unittest.main()
