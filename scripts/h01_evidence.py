#!/usr/bin/env python3
"""Validate two H01 reports; emit review-pending evidence, never admission."""

import argparse
import hashlib
import json
import re
import sys
from pathlib import Path

MAX_BYTES = 2 * 1024 * 1024
MAX_DEVICES = 4096


class EvidenceError(ValueError):
    pass


def require(condition, message):
    if not condition:
        raise EvidenceError(message)


def unique_object(pairs):
    result = {}
    for key, value in pairs:
        require(key not in result, "duplicate JSON key")
        result[key] = value
    return result


def keys(value, expected):
    require(type(value) is dict and set(value) == set(expected), "unexpected fields")


def integer(value, minimum, maximum):
    require(type(value) is int and minimum <= value <= maximum, "invalid integer")


def hex_field(value, width):
    require(type(value) is str and re.fullmatch(
        r"0x[0-9a-f]{" + str(width) + r"}", value
    ) is not None, "invalid hex field")


def identity(record):
    hex_field(record["vendor"], 4)
    hex_field(record["device"], 4)
    hex_field(record["revision"], 2)
    require(record["vendor"] not in ("0x0000", "0xffff"), "invalid vendor")
    require(record["device"] != "0xffff", "invalid device")


def validate(report):
    require(type(report) is dict, "report must be an object")
    schema = report.get("schema")
    require(report.get("hardware_verified") is False, "untrusted hardware claim")
    if schema == "phigpu.pci-inventory.v1":
        keys(report, ("schema", "source", "hardware_verified",
                      "total_pci_functions", "display_candidates"))
        require(report["source"] == "linux-sysfs-identity", "source mismatch")
        integer(report["total_pci_functions"], 0, MAX_DEVICES)
        count = report["total_pci_functions"]
    elif schema == "phigpu.windows-pci-inventory.v1":
        keys(report, ("schema", "source", "hardware_verified", "segment_known",
                      "display_candidate_count", "display_candidates"))
        require(report["source"] == "windows-pnp-display", "source mismatch")
        require(report["segment_known"] is False, "unexpected segment claim")
        integer(report["display_candidate_count"], 0, MAX_DEVICES)
        count = report["display_candidate_count"]
    else:
        raise EvidenceError("unsupported schema")
    records = report["display_candidates"]
    require(type(records) is list and 0 < len(records) <= count, "empty or invalid candidate count")
    if schema == "phigpu.windows-pci-inventory.v1":
        require(len(records) == count, "candidate count mismatch")
    seen = set()
    for record in records:
        if schema == "phigpu.pci-inventory.v1":
            keys(record, ("bdf", "vendor", "device", "class", "revision"))
            require(type(record["bdf"]) is str and re.fullmatch(
                r"[0-9a-f]{4}:[0-9a-f]{2}:[01][0-9a-f]\.[0-7]", record["bdf"]
            ) is not None, "invalid BDF")
            require(record["bdf"] not in seen, "duplicate BDF")
            seen.add(record["bdf"])
            hex_field(record["class"], 6)
            require(record["class"].startswith("0x03"), "not a display candidate")
        else:
            keys(record, ("vendor", "device", "subsystem", "revision",
                          "segment", "bus", "slot", "function"))
            hex_field(record["subsystem"], 8)
            require(record["segment"] is None, "invented PCI segment")
            integer(record["bus"], 0, 255)
            integer(record["slot"], 0, 31)
            integer(record["function"], 0, 7)
        identity(record)
    return report


def load(path):
    with Path(path).open("rb") as stream:
        raw = stream.read(MAX_BYTES + 1)
    require(len(raw) <= MAX_BYTES, "report exceeds size limit")
    # Windows PowerShell 5.1 redirection can emit UTF-16 with a BOM.
    if raw.startswith((b"\xff\xfe", b"\xfe\xff")):
        decoded = raw.decode("utf-16")
    else:
        decoded = raw.decode("utf-8-sig")
    report = json.loads(decoded, object_pairs_hook=unique_object)
    return validate(report), hashlib.sha256(raw).hexdigest()


def prepare(first, second, revision, environment):
    require(type(revision) is str and re.fullmatch(r"[0-9a-f]{40}", revision)
            is not None and revision != "0" * 40, "invalid revision")
    require(environment in ("physical", "virtual", "container", "unknown"),
            "invalid environment")
    require(not Path(first).samefile(second), "use separate capture files")
    a, digest_a = load(first)
    b, digest_b = load(second)
    require(a == b, "capture reports differ")
    return {
        "schema": "phigpu.h01-review-intake.v1",
        "claimed_revision": revision,
        "claimed_environment": environment,
        "capture_sha256": [digest_a, digest_b],
        "observation": a,
        "status": "REVIEW_PENDING",
        "hardware_verified": False,
        "h02_admitted": False,
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("first")
    parser.add_argument("second")
    parser.add_argument("--revision", required=True)
    parser.add_argument("--environment", required=True,
                        choices=("physical", "virtual", "container", "unknown"))
    args = parser.parse_args()
    try:
        record = prepare(args.first, args.second, args.revision, args.environment)
    except (OSError, ValueError, RecursionError):
        print("H01 intake failed: invalid, inconsistent or unreadable input", file=sys.stderr)
        return 1
    print(json.dumps(record, indent=2, sort_keys=True))
    return 0


if __name__ == "__main__":
    sys.exit(main())
