$ErrorActionPreference = 'Stop'
$library = Join-Path $env:TSM_LHM_DIR 'LibreHardwareMonitorLib.dll'
[void][System.Reflection.Assembly]::LoadFrom($library)

$computer = New-Object LibreHardwareMonitor.Hardware.Computer
$computer.IsCpuEnabled = $true
$computer.IsMotherboardEnabled = $true
$computer.IsControllerEnabled = $true
$computer.Open()

$intervalMs = [int]$env:TSM_LHM_INTERVAL_MS
if ($intervalMs -le 0) { $intervalMs = 1000 }
$once = $env:TSM_LHM_ONCE -eq '1'
$invariant = [System.Globalization.CultureInfo]::InvariantCulture

function Add-Readings($hardware, $readings) {
    $hardware.Update()
    foreach ($sensor in $hardware.Sensors) {
        if ($null -eq $sensor.Value) { continue }
        $type = [string]$sensor.SensorType
        if ($type -ne 'Control' -and -not ($type -eq 'Temperature' -and [string]$hardware.HardwareType -eq 'Cpu')) { continue }
        $value = ([double]$sensor.Value).ToString('R', $invariant)
        [void]$readings.Add(('{0}|{1}|{2}|{3}|{4}' -f $hardware.HardwareType, $hardware.Name, $sensor.SensorType, $sensor.Name, $value))
    }
    foreach ($sub in $hardware.SubHardware) {
        Add-Readings $sub $readings
    }
}

try {
    while ($true) {
        $readings = New-Object System.Collections.ArrayList
        foreach ($hardware in $computer.Hardware) {
            Add-Readings $hardware $readings
        }
        [Console]::Out.WriteLine('BEGIN')
        foreach ($line in $readings) { [Console]::Out.WriteLine($line) }
        [Console]::Out.WriteLine('END')
        [Console]::Out.Flush()
        if ($once) { break }
        Start-Sleep -Milliseconds $intervalMs
    }
}
finally {
    $computer.Close()
}
