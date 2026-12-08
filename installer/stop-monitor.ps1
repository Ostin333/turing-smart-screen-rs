param(
    [Parameter(Mandatory = $true)][string]$Folder,
    [switch]$Check,
    [switch]$CheckTask,
    [switch]$RetargetTask
)

Add-Type -Namespace TuringSystemMonitor -Name Native -MemberDefinition @'
[DllImport("kernel32.dll", SetLastError = true)]
public static extern System.IntPtr OpenProcess(int access, bool inherit, int processId);
[DllImport("kernel32.dll", CharSet = CharSet.Unicode, SetLastError = true)]
public static extern bool QueryFullProcessImageName(System.IntPtr process, int flags, System.Text.StringBuilder path, ref int size);
[DllImport("kernel32.dll")]
public static extern bool CloseHandle(System.IntPtr handle);
'@

$queryLimitedInformation = 0x1000
$folderPrefix = $Folder.TrimEnd('\') + '\'

function Get-ImagePath([int]$processId) {
    $handle = [TuringSystemMonitor.Native]::OpenProcess($queryLimitedInformation, $false, $processId)
    if ($handle -eq [IntPtr]::Zero) { return $null }
    try {
        $buffer = New-Object System.Text.StringBuilder 1024
        $size = $buffer.Capacity
        if ([TuringSystemMonitor.Native]::QueryFullProcessImageName($handle, 0, $buffer, [ref]$size)) {
            return $buffer.ToString()
        }
        return $null
    } finally {
        [TuringSystemMonitor.Native]::CloseHandle($handle) | Out-Null
    }
}

function Get-AppProcesses {
    Get-Process TuringSystemMonitor, main, configure, theme-editor -ErrorAction SilentlyContinue | Where-Object {
        $path = Get-ImagePath $_.Id
        $path -and $path.StartsWith($folderPrefix, [StringComparison]::OrdinalIgnoreCase)
    }
}

function Get-LockedLibraries {
    $external = Join-Path $Folder "external"
    if (-not (Test-Path $external)) { return @() }
    @(Get-ChildItem $external -Recurse -File -Filter *.dll | Where-Object {
        try {
            $stream = [IO.File]::Open($_.FullName, [IO.FileMode]::Open, [IO.FileAccess]::ReadWrite, [IO.FileShare]::None)
            $stream.Close()
            $false
        } catch {
            $true
        }
    })
}

function Test-IsHelperCommand([string]$commandLine) {
    if (-not $commandLine) { return $false }
    $match = [regex]::Match($commandLine, '-EncodedCommand\s+(\S+)', 'IgnoreCase')
    if (-not $match.Success) { return $false }
    try {
        $script = [Text.Encoding]::Unicode.GetString([Convert]::FromBase64String($match.Groups[1].Value))
    } catch {
        return $false
    }
    $script.Contains('TSM_LHM_DIR')
}

function Get-HelperProcesses {
    Get-CimInstance Win32_Process -Filter "Name='powershell.exe' OR Name='pwsh.exe'" -ErrorAction SilentlyContinue |
        Where-Object { $_.ProcessId -ne $PID -and (Test-IsHelperCommand $_.CommandLine) } |
        ForEach-Object { Get-Process -Id $_.ProcessId -ErrorAction SilentlyContinue }
}

function Test-InUse {
    [bool](Get-AppProcesses) -or (Get-LockedLibraries).Count -gt 0
}

$taskName = "TuringSystemMonitor"
$appCommand = "<Command>" + [Security.SecurityElement]::Escape($folderPrefix + "TuringSystemMonitor.exe") + "</Command>"

function Get-TaskDefinition {
    (& schtasks.exe /Query /TN $taskName /XML 2>$null) -join "`r`n"
}

if ($CheckTask) {
    $definition = Get-TaskDefinition
    if ($definition -and $definition.IndexOf($appCommand, [StringComparison]::OrdinalIgnoreCase) -lt 0) { exit 0 } else { exit 1 }
}

if ($RetargetTask) {
    $definition = Get-TaskDefinition
    if (-not $definition) { exit 1 }
    $updated = [regex]::Replace($definition, '<Command>[^<]*</Command>', $appCommand.Replace('$', '$$'))
    $file = Join-Path $env:TEMP "turing-system-monitor-task.xml"
    [IO.File]::WriteAllText($file, $updated, [Text.Encoding]::Unicode)
    & schtasks.exe /Create /TN $taskName /XML $file /F | Out-Null
    $result = $LASTEXITCODE
    Remove-Item $file -ErrorAction SilentlyContinue
    exit $result
}

if ($Check) {
    if (Test-InUse) { exit 0 } else { exit 1 }
}

& schtasks.exe /End /TN $taskName 2>&1 | Out-Null
Get-AppProcesses | Stop-Process -Force -ErrorAction SilentlyContinue
Get-HelperProcesses | Where-Object { $_.Id -ne $PID } | Stop-Process -Force -ErrorAction SilentlyContinue
Start-Sleep -Milliseconds 1500
if (-not (Test-InUse)) { exit 0 }

$isAdmin = ([Security.Principal.WindowsPrincipal][Security.Principal.WindowsIdentity]::GetCurrent()).IsInRole(
    [Security.Principal.WindowsBuiltInRole]::Administrator)
if ($isAdmin) { exit 1 }

$arguments = "-NoProfile -ExecutionPolicy Bypass -WindowStyle Hidden -File `"$PSCommandPath`" -Folder `"$Folder`""
try {
    Start-Process powershell.exe -Verb RunAs -WindowStyle Hidden -Wait -ArgumentList $arguments
} catch {
    exit 1
}
if (Test-InUse) { exit 1 } else { exit 0 }
