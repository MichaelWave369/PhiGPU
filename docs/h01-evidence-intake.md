# H01-C: Physical observation intake and review

PR #11 merged at 3deb1550fe8960a3e16d8dcc860b3a1b620d8f49; exact-head CI 46810365696 passed. Neither collector has a reviewed physical witness yet.

On an isolated test host, use a clean reviewed checkout. Record its full commit SHA. Capture the collector twice in separate invocations. Check each exit code before proceeding; if either fails, discard the capture and investigate. Do not change drivers, elevate, bypass execution policy or publish raw host identifiers.

Windows PowerShell 5.1 example (from the checkout root):

```powershell
git rev-parse HEAD
git status --porcelain
powershell.exe -NoProfile -File .\scripts\windows_pci_inventory.ps1 > "$env:TEMP\phigpu-a.json"
if ($LASTEXITCODE -ne 0) { throw 'Capture A failed' }
powershell.exe -NoProfile -File .\scripts\windows_pci_inventory.ps1 > "$env:TEMP\phigpu-b.json"
if ($LASTEXITCODE -ne 0) { throw 'Capture B failed' }
```

Linux example:

```sh
git rev-parse HEAD
git status --porcelain
python3 scripts/pci_inventory.py > /tmp/phigpu-a.json && python3 scripts/pci_inventory.py > /tmp/phigpu-b.json
```

Keep the files private until reviewed. The intake requires Python 3 and can run offline on a separate review machine. It accepts UTF-8 (with optional BOM) and BOM-marked UTF-16. Example (substitute the actual full commit and actual environment):

```sh
python3 scripts/h01_evidence.py phigpu-a.json phigpu-b.json --revision FULL_COMMIT_SHA --environment physical
```

The tool rejects unexpected fields, duplicate JSON keys, invalid IDs, count discrepancies, mismatched captures, empty candidate lists, oversized input and false verification claims. It preserves Windows duplicate public identities and never invents segments. It hashes exact input bytes, does not read live hardware, and always emits REVIEW_PENDING. Two separate files and matching reports do not prove independent capture or physical provenance. Revision and environment are supplied claims, not authenticated attestations.

## Manual review checklist

- Confirm actual isolated physical host provenance, clean tested revision and successful separate invocations.
- Record OS and collector runtime versions, capture dates and independent comparison method (e.g. Device Manager on Windows).
- Match vendor, device, revision and available location with the independent source; investigate all discrepancies.
- Review output for privacy before public sharing. Keep full instance IDs, hostnames and serials out of the repository.
- Record a reviewer decision with scope and limitations in a separate evidence PR. Do not edit the intake output to imply approval.
- Windows display-class observations do not establish full PCI segment or Linux base-class coverage. No hardware authorization follows automatically.

H01 acceptance remains a manual reviewed decision. H02 requires its own resource ownership and exclusion witnesses. No physical device programming is permitted by this intake.
