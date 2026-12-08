param(
    [string]$Version = "0.0.0-dev",
    [string]$BuildDir = "target\release"
)

$ErrorActionPreference = "Stop"
$root = Split-Path -Parent $PSScriptRoot
Set-Location $root

$compiler = Get-Command iscc.exe -ErrorAction SilentlyContinue
$candidates = @(@(
    $(if ($compiler) { $compiler.Source }),
    "${env:ProgramFiles(x86)}\Inno Setup 6\ISCC.exe",
    "$env:ProgramFiles\Inno Setup 6\ISCC.exe",
    "$env:LOCALAPPDATA\Programs\Inno Setup 6\ISCC.exe"
) | Where-Object { $_ -and (Test-Path $_) })
if (-not $candidates) { throw "Inno Setup 6 is not installed. Install it with: winget install JRSoftware.InnoSetup" }

$buildPath = (Resolve-Path $BuildDir).Path
& $candidates[0] /Q "/DAppVersion=$Version" "/DBuildDir=$buildPath" installer\turing-system-monitor.iss
if ($LASTEXITCODE -ne 0) { throw "Inno Setup failed with exit code $LASTEXITCODE" }
Write-Output (Resolve-Path "dist\TuringSystemMonitor-Setup-$Version.exe").Path
