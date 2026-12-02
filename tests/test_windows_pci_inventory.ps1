$ErrorActionPreference = 'Stop'
Set-StrictMode -Version Latest
. (Join-Path $PSScriptRoot '../scripts/windows_pci_inventory_lib.ps1')

function Assert-True($Condition, [string]$Message) {
    if (-not $Condition) { throw $Message }
}
function Assert-Throws([scriptblock]$Action) {
    $threw = $false
    try { & $Action | Out-Null } catch { $threw = $true }
    Assert-True $threw 'Expected rejection'
}
function New-Record {
    param([string]$Id = 'PCI\VEN_10DE&DEV_1234&SUBSYS_01020304&REV_A1\PRIVATE-123',
        $Bus = 2, $Address = 0x00030001)
    [pscustomobject]@{ InstanceId = $Id; Bus = $Bus; Address = $Address }
}

$record = New-Record
$parsed = Convert-PhiPciRecord $record
Assert-True ($parsed.vendor -eq '0x10de') 'Vendor mismatch'
Assert-True ($parsed.device -eq '0x1234') 'Device mismatch'
Assert-True ($parsed.subsystem -eq '0x01020304') 'Subsystem mismatch'
Assert-True ($parsed.revision -eq '0xa1') 'Revision mismatch'
Assert-True ($parsed.bus -eq 2 -and $parsed.slot -eq 3 -and $parsed.function -eq 1) 'Location mismatch'
Assert-True ($null -eq $parsed.segment) 'Invented segment'
Write-Output 'PASS identity and location'

foreach ($id in @('USB\VEN_10DE&DEV_1234&SUBSYS_01020304&REV_A1\X',
    'PCI\VEN_10DE&DEV_1234&SUBSYS_01020304\X',
    'PCI\VEN_FFFF&DEV_1234&SUBSYS_01020304&REV_A1\X',
    'PCI\VEN_10DE&DEV_FFFF&SUBSYS_01020304&REV_A1\X')) {
    Assert-Throws { Convert-PhiPciRecord (New-Record -Id $id) }
}
Write-Output 'PASS malformed identities'

foreach ($bus in @(-1, 256, $null, '2')) {
    Assert-Throws { Convert-PhiPciRecord (New-Record -Bus $bus) }
}
foreach ($address in @(-1, 0x00200000, 8, $null, '1')) {
    Assert-Throws { Convert-PhiPciRecord (New-Record -Address $address) }
}
Write-Output 'PASS invalid locations'

Assert-Throws { Convert-PhiPciSnapshot -Records @($record, $record) }
Write-Output 'PASS duplicate instance rejection'

$other = New-Record -Id 'PCI\VEN_1002&DEV_5678&SUBSYS_01020304&REV_01\PRIVATE-456' -Bus 1
$report = Get-PhiStableInventory { $record; $other }
Assert-True ($report.display_candidate_count -eq 2) 'Count mismatch'
Assert-True ($report.display_candidates[0].bus -eq 1) 'Sort mismatch'
Assert-True (-not $report.hardware_verified -and -not $report.segment_known) 'False evidence'
$json = ConvertTo-Json $report -Depth 6
Assert-True ($json -notmatch 'PRIVATE|private_id|InstanceId') 'Private ID leaked'
Write-Output 'PASS stable public inventory'

$empty = Get-PhiStableInventory { }
Assert-True ($empty.display_candidate_count -eq 0) 'Empty count mismatch'
Assert-True (-not $empty.hardware_verified) 'Empty evidence mismatch'
Write-Output 'PASS empty inventory'

$script:counter = 0
Assert-Throws {
    Get-PhiStableInventory {
        $script:counter++
        if ($script:counter -eq 1) { $record } else { $other }
    }
}
Write-Output 'PASS snapshot change rejection'

$same = New-Record -Id 'PCI\VEN_10DE&DEV_1234&SUBSYS_01020304&REV_A1\PRIVATE-999'
$duplicates = Get-PhiStableInventory { $record; $same }
Assert-True ($duplicates.display_candidate_count -eq 2) 'Identical public identities collapsed'
Write-Output 'PASS distinct instance multiplicity'

$script:counter = 0
$reordered = Get-PhiStableInventory {
    $script:counter++
    if ($script:counter -eq 1) { $record; $other } else { $other; $record }
}
Assert-True ($reordered.display_candidate_count -eq 2) 'Ordering affected stability'
Write-Output 'PASS enumeration order independence'

Assert-Throws { Get-PhiStableInventory { throw 'Provider failure' } }
Write-Output 'PASS provider failure rejection'
