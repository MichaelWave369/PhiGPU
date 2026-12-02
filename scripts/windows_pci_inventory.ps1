# Windows PowerShell 5.1; no elevation or device changes required.
[CmdletBinding()]
param()
$ErrorActionPreference = 'Stop'
Set-StrictMode -Version Latest
. (Join-Path $PSScriptRoot 'windows_pci_inventory_lib.ps1')

try {
    if ($env:OS -ne 'Windows_NT') { throw 'Windows is required' }
    $report = Get-PhiStableInventory -ReadSnapshot {
        # Query present devices only, then restrict to PCI enumerated Display class.
        $devices = @(Get-PnpDevice -PresentOnly -ErrorAction Stop |
            Where-Object { $_.Class -eq 'Display' -and $_.InstanceId -like 'PCI\*' })
        if ($devices.Count -gt 4096) { throw 'PCI inventory exceeds limit' }
        foreach ($device in $devices) {
            $bus = Get-PnpDeviceProperty -InstanceId $device.InstanceId `
                -KeyName 'DEVPKEY_Device_BusNumber' -ErrorAction Stop
            $address = Get-PnpDeviceProperty -InstanceId $device.InstanceId `
                -KeyName 'DEVPKEY_Device_Address' -ErrorAction Stop
            [pscustomobject]@{
                InstanceId = $device.InstanceId
                Bus = $bus.Data
                Address = $address.Data
            }
        }
    }
    ConvertTo-Json -InputObject $report -Depth 6
} catch {
    # Do not emit provider errors that may contain full PnP instance IDs.
    [Console]::Error.WriteLine('PCI inventory failed: query, identity, location or stability check failed.')
    exit 1
}
