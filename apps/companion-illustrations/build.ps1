# Converts the source illustrations (units/<unit id>.png) into the images served by the companion app
# (apps/companion/images/units/<unit id>.jpg). Run it again after adding or replacing a source:
#
#     powershell -ExecutionPolicy Bypass -File apps/companion-illustrations/build.ps1
#
# Needs Windows PowerShell 5.1 (System.Drawing), nothing to install. Every image is rebuilt from its source on each run.

$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Drawing

# A unit card is at most 800 CSS pixels wide, and its illustration sits under a white veil that hides compression.
$width = 800
$quality = 60

$root = Split-Path (Split-Path $PSScriptRoot)
$companion = Join-Path $root 'apps/companion'
$output = Join-Path $companion 'images/units'
New-Item -ItemType Directory -Force $output | Out-Null

$units = (Get-Content -Raw -Encoding UTF8 (Join-Path $root 'bundle/regiment.json') | ConvertFrom-Json).unites.PSObject.Properties.Name
$regimentJs = Get-Content -Raw -Encoding UTF8 (Join-Path $companion 'js/Regiment.js')
$illustratedUnits = [regex]::Match($regimentJs, '#illustratedUnits = \[([^\]]*)\]').Groups[1].Value

$codec = [System.Drawing.Imaging.ImageCodecInfo]::GetImageEncoders() | Where-Object MimeType -eq 'image/jpeg'
$parameters = New-Object System.Drawing.Imaging.EncoderParameters 1
$parameters.Param[0] = New-Object System.Drawing.Imaging.EncoderParameter ([System.Drawing.Imaging.Encoder]::Quality), ([long]$quality)

# Without mirrored edges, resizing blends the border of the image with black.
$attributes = New-Object System.Drawing.Imaging.ImageAttributes
$attributes.SetWrapMode('TileFlipXY')

$sources = Get-ChildItem (Join-Path $PSScriptRoot 'units') -Filter *.png | Sort-Object Name
foreach ($source in $sources) {
    $id = $source.BaseName
    $target = Join-Path $output "$id.jpg"

    $image = [System.Drawing.Image]::FromFile($source.FullName)
    $height = [int][math]::Round($width * $image.Height / $image.Width)
    $resized = New-Object System.Drawing.Bitmap $width, $height, ([System.Drawing.Imaging.PixelFormat]::Format24bppRgb)
    $graphics = [System.Drawing.Graphics]::FromImage($resized)
    $graphics.Clear([System.Drawing.Color]::White)
    $graphics.InterpolationMode = 'HighQualityBicubic'
    $graphics.PixelOffsetMode = 'HighQuality'
    $area = New-Object System.Drawing.Rectangle 0, 0, $width, $height
    $graphics.DrawImage($image, $area, 0, 0, $image.Width, $image.Height, 'Pixel', $attributes)
    $resized.Save($target, $codec, $parameters)
    $graphics.Dispose()
    $resized.Dispose()
    $image.Dispose()

    Write-Output ('{0}.jpg: {1}x{2}, {3:N0} KB' -f $id, $width, $height, ((Get-Item $target).Length / 1KB))
    if ($units -cnotcontains $id) { Write-Warning "$id is not a unit of the bundle: check the file name." }
    if ($illustratedUnits -cnotmatch "'$([regex]::Escape($id))'") { Write-Warning "$id is missing from #illustratedUnits in Regiment.js: it will not be displayed." }
}

Get-ChildItem $output -Filter *.jpg | Where-Object { $sources.BaseName -cnotcontains $_.BaseName } | ForEach-Object {
    Write-Warning "$($_.Name) has no source illustration."
}
