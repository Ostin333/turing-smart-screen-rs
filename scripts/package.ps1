param(
    [string]$Version = "dev",
    [string]$BuildDir = "target\release",
    [string]$OutDir = "dist"
)

$ErrorActionPreference = "Stop"
$root = Split-Path -Parent $PSScriptRoot
Set-Location $root

$name = "TuringSystemMonitor-$Version-windows-x64"
$staging = Join-Path $OutDir $name
if (Test-Path $staging) { Remove-Item $staging -Recurse -Force }
New-Item -ItemType Directory $staging | Out-Null

foreach ($exe in "main.exe", "configure.exe", "theme-editor.exe") {
    Copy-Item (Join-Path $BuildDir $exe) $staging
}
Copy-Item config.yaml, LICENSE, README.md $staging
Copy-Item res (Join-Path $staging "res") -Recurse
Copy-Item external (Join-Path $staging "external") -Recurse

$zip = Join-Path $OutDir "$name.zip"
if (Test-Path $zip) { Remove-Item $zip -Force }
Compress-Archive -Path (Join-Path $staging "*") -DestinationPath $zip -CompressionLevel Optimal
Remove-Item $staging -Recurse -Force
Write-Output (Resolve-Path $zip).Path
