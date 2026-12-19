param(
    [Parameter(Mandatory)][string]$Theme,
    [string]$Reference,
    [int]$Scale = 2,
    [switch]$NoPreview
)

$ErrorActionPreference = 'Stop'
$repo = Split-Path $PSScriptRoot -Parent
$themeDir = Join-Path $repo "res\themes\$Theme"
if (-not (Test-Path (Join-Path $themeDir 'theme.yaml'))) { throw "No theme.yaml in $themeDir" }

$renderer = Join-Path $repo 'target\debug\examples\render_theme.exe'
if (-not (Test-Path $renderer)) {
    Push-Location $repo
    try { cargo build -q -p tsm-monitor --example render_theme } finally { Pop-Location }
    if ($LASTEXITCODE -ne 0) { throw 'Cannot build render_theme' }
}

$outDir = Join-Path $repo 'target\theme-compare'
New-Item -ItemType Directory -Force $outDir | Out-Null
$render = Join-Path $outDir "$Theme.render.png"
$env:TSM_PROGRAM_DIR = $repo
& $renderer $Theme $render | Out-Null
if ($LASTEXITCODE -ne 0) { throw "Rendering $Theme failed" }
if (-not $NoPreview) { Copy-Item $render (Join-Path $themeDir 'preview.png') -Force }

if (-not $Reference) {
    $example = Join-Path $themeDir 'theme_example.png'
    $Reference = if (Test-Path $example) { $example } else { Join-Path $themeDir 'background.png' }
}

Add-Type -AssemblyName System.Drawing
$left = [System.Drawing.Image]::FromFile((Resolve-Path $Reference))
$right = [System.Drawing.Image]::FromFile($render)
try {
    $gap = 12
    $width = ($left.Width + $right.Width) * $Scale + $gap
    $height = [math]::Max($left.Height, $right.Height) * $Scale
    $sheet = New-Object System.Drawing.Bitmap $width, $height
    $graphics = [System.Drawing.Graphics]::FromImage($sheet)
    $graphics.InterpolationMode = [System.Drawing.Drawing2D.InterpolationMode]::NearestNeighbor
    $graphics.PixelOffsetMode = [System.Drawing.Drawing2D.PixelOffsetMode]::Half
    $graphics.Clear([System.Drawing.Color]::Magenta)
    $graphics.DrawImage($left, 0, 0, $left.Width * $Scale, $left.Height * $Scale)
    $graphics.DrawImage($right, $left.Width * $Scale + $gap, 0, $right.Width * $Scale, $right.Height * $Scale)
    $graphics.Dispose()
    $comparison = Join-Path $outDir "$Theme.compare.png"
    $sheet.Save($comparison)
    $sheet.Dispose()
} finally {
    $left.Dispose()
    $right.Dispose()
}
$comparison
