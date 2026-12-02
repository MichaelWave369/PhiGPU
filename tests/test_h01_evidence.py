import hashlib
import json
import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "scripts"))
import h01_evidence as evidence


REV = "a" * 40


def linux():
    return {
        "schema": "phigpu.pci-inventory.v1",
        "source": "linux-sysfs-identity",
        "hardware_verified": False,
        "total_pci_functions": 2,
        "display_candidates": [{
            "bdf": "0000:01:00.0", "vendor": "0x10de", "device": "0x1234",
            "class": "0x030000", "revision": "0x01",
        }],
    }


def windows():
    return {
        "schema": "phigpu.windows-pci-inventory.v1",
        "source": "windows-pnp-display",
        "hardware_verified": False,
        "segment_known": False,
        "display_candidate_count": 1,
        "display_candidates": [{
            "vendor": "0x10de", "device": "0x1234", "subsystem": "0x12345678",
            "revision": "0x01", "segment": None, "bus": 1, "slot": 0, "function": 0,
        }],
    }


class EvidenceTests(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.a = Path(temp.name) / "a.json"
        self.b = Path(temp.name) / "b.json"

    def write_pair(self, report):
        self.a.write_text(json.dumps(report), encoding="utf-8")
        self.b.write_text(json.dumps(report, indent=2), encoding="utf-16")

    def prepare(self):
        return evidence.prepare(self.a, self.b, REV, "physical")

    def test_linux_and_windows_intake(self):
        for report in (linux(), windows()):
            self.write_pair(report)
            result = self.prepare()
            self.assertEqual(result["observation"], report)
            self.assertEqual(result["status"], "REVIEW_PENDING")
            self.assertFalse(result["hardware_verified"])
            self.assertFalse(result["h02_admitted"])
            self.assertEqual(result["capture_sha256"], [
                hashlib.sha256(p.read_bytes()).hexdigest() for p in (self.a, self.b)
            ])

    def test_same_file_rejected(self):
        self.write_pair(linux())
        with self.assertRaises(evidence.EvidenceError):
            evidence.prepare(self.a, self.a, REV, "physical")

    def test_mismatch_rejected(self):
        self.write_pair(linux())
        self.b.write_text(json.dumps(windows()))
        with self.assertRaises(evidence.EvidenceError):
            self.prepare()

    def test_private_or_extra_fields_rejected(self):
        for report in (linux(), windows()):
            report["display_candidates"][0]["private_id"] = "secret"
            with self.assertRaises(evidence.EvidenceError):
                evidence.validate(report)

    def test_false_verification_and_empty_rejected(self):
        for report in (linux(), windows()):
            report["hardware_verified"] = True
            with self.assertRaises(evidence.EvidenceError):
                evidence.validate(report)
            report["hardware_verified"] = False
            report["display_candidates"] = []
            with self.assertRaises(evidence.EvidenceError):
                evidence.validate(report)

    def test_linux_duplicate_and_non_display_rejected(self):
        report = linux()
        report["display_candidates"] *= 2
        with self.assertRaises(evidence.EvidenceError):
            evidence.validate(report)
        report = linux()
        report["display_candidates"][0]["class"] = "0x020000"
        with self.assertRaises(evidence.EvidenceError):
            evidence.validate(report)

    def test_windows_public_duplicates_preserved(self):
        report = windows()
        report["display_candidates"] *= 2
        report["display_candidate_count"] = 2
        self.assertEqual(evidence.validate(report), report)

    def test_windows_invalid_segment_location_and_count(self):
        for field, value in (("segment", 0), ("bus", True), ("slot", 32),
                             ("function", 8)):
            report = windows()
            report["display_candidates"][0][field] = value
            with self.assertRaises(evidence.EvidenceError):
                evidence.validate(report)
        report = windows()
        report["display_candidate_count"] = 2
        with self.assertRaises(evidence.EvidenceError):
            evidence.validate(report)

    def test_invalid_metadata(self):
        self.write_pair(linux())
        for revision, environment in (("main", "physical"), (REV, "verified"),
                                      ("0" * 40, "physical")):
            with self.assertRaises(evidence.EvidenceError):
                evidence.prepare(self.a, self.b, revision, environment)

    def test_duplicate_json_key_rejected(self):
        self.write_pair(linux())
        self.a.write_text('{"schema":"x","schema":"y"}')
        with self.assertRaises(evidence.EvidenceError):
            self.prepare()

    def test_size_limit(self):
        self.write_pair(linux())
        self.a.write_bytes(b" " * (evidence.MAX_BYTES + 1))
        with self.assertRaises(evidence.EvidenceError):
            self.prepare()

    def test_bad_identity(self):
        for key, value in (("vendor", "0xffff"), ("device", "0xffff"),
                           ("revision", "0x1"), ("bdf", "0000:01:20.0")):
            report = linux()
            report["display_candidates"][0][key] = value
            with self.assertRaises(evidence.EvidenceError):
                evidence.validate(report)


if __name__ == "__main__":
    unittest.main()
