# Read-only PnP identity conversion. No device changes.
Set-StrictMode -Version Latest

function Convert-PhiPciRecord {
    param([Parameter(Mandatory=$true)]$Record)
    $id = [string]$Record.InstanceId
    $pattern = '^PCI\\VEN_([0-9A-F]{4})&DEV_([0-9A-F]{4})&SUBSYS_([0-9A-F]{8})&REV_([0-9A-F]{2})\\[^\\]+$'
    if ($id.Length -gt 1024 -or $id -notmatch $pattern) {
        throw 'Malformed PCI display identity'
    }
    $vendor = $Matches[1].ToLowerInvariant()
    $device = $Matches[2].ToLowerInvariant()
    $subsystem = $Matches[3].ToLowerInvariant()
    $revision = $Matches[4].ToLowerInvariant()
    if ($vendor -in @('0000', 'ffff') -or $device -eq 'ffff') {
        throw 'Invalid PCI display identity'
    }
    if ($null -eq $Record.Bus -or $null -eq $Record.Address) {
        throw 'Missing PCI location property'
    }
    if ($Record.Bus -isnot [int] -and $Record.Bus -isnot [uint32]) {
        throw 'Invalid PCI bus property type'
    }
    if ($Record.Address -isnot [int] -and $Record.Address -isnot [uint32]) {
        throw 'Invalid PCI address property type'
    }
    $bus = [long]$Record.Bus
    $address = [long]$Record.Address
    if ($bus -lt 0 -or $bus -gt 255 -or $address -lt 0 -or $address -gt 0xffffffffL) {
        throw 'Unsupported PCI bus or address'
    }
    $slot = $address -shr 16
    $function = $address -band 0xffff
    if ($slot -gt 31 -or $function -gt 7) {
        throw 'Invalid PCI device or function'
    }
    [pscustomobject][ordered]@{
        vendor = "0x$vendor"
        device = "0x$device"
        subsystem = "0x$subsystem"
        revision = "0x$revision"
        segment = $null
        bus = [int]$bus
        slot = [int]$slot
        function = [int]$function
    }
}

function Convert-PhiPciSnapshot {
    param([AllowEmptyCollection()][object[]]$Records)
    if ($Records.Count -gt 4096) { throw 'PCI inventory exceeds limit' }
    $seen = @{}
    foreach ($record in $Records) {
        $id = [string]$record.InstanceId
        if ($seen.ContainsKey($id)) { throw 'Duplicate PnP identity' }
        $seen[$id] = $true
        $identity = Convert-PhiPciRecord -Record $record
        # Retain full instance IDs only for in-process stability comparison.
        [pscustomobject][ordered]@{
            private_id = $id.ToUpperInvariant()
            identity = $identity
        }
    }
}

function Get-PhiStableInventory {
    param([Parameter(Mandatory=$true)][scriptblock]$ReadSnapshot)
    $first = @(Convert-PhiPciSnapshot -Records @(& $ReadSnapshot) | Sort-Object private_id)
    $second = @(Convert-PhiPciSnapshot -Records @(& $ReadSnapshot) | Sort-Object private_id)
    $a = ConvertTo-Json -InputObject $first -Depth 6 -Compress
    $b = ConvertTo-Json -InputObject $second -Depth 6 -Compress
    if ($a -cne $b) { throw 'PCI display snapshot changed between reads' }
    $public = @($first | ForEach-Object { $_.identity } |
        Sort-Object bus, slot, function, vendor, device, subsystem, revision)
    [pscustomobject][ordered]@{
        schema = 'phigpu.windows-pci-inventory.v1'
        source = 'windows-pnp-display'
        hardware_verified = $false
        segment_known = $false
        display_candidate_count = $public.Count
        display_candidates = $public
    }
}
