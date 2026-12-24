# Converts the 23 web portrait JPGs (320x320) into raw RGBA8888 160x160
# assets for the native client, and copies the source JPGs for provenance.
# Output: native/assets/portraits/<key>.jpg and native/assets/portraits_rgba/<key>.rgba
# Each .rgba file is 160 * 160 * 4 = 102400 bytes, row-major RGBA, no header.
param(
    [string]$SourceDir = (Join-Path $PSScriptRoot "..\src\assets\portraits"),
    [string]$NativeAssets = (Join-Path $PSScriptRoot "..\native\assets")
)

$ErrorActionPreference = "Stop"
Add-Type -AssemblyName System.Drawing

$size = 160
$jpgOut = Join-Path $NativeAssets "portraits"
$rgbaOut = Join-Path $NativeAssets "portraits_rgba"
New-Item -ItemType Directory -Force -Path $jpgOut, $rgbaOut | Out-Null

$files = Get-ChildItem -Path $SourceDir -Filter *.jpg | Sort-Object Name
if ($files.Count -eq 0) { throw "No JPG portraits found in $SourceDir" }

foreach ($file in $files) {
    $key = [System.IO.Path]::GetFileNameWithoutExtension($file.Name)
    Copy-Item -Force $file.FullName (Join-Path $jpgOut $file.Name)

    $src = [System.Drawing.Image]::FromFile($file.FullName)
    try {
        $bmp = New-Object System.Drawing.Bitmap($size, $size, [System.Drawing.Imaging.PixelFormat]::Format32bppArgb)
        try {
            $g = [System.Drawing.Graphics]::FromImage($bmp)
            try {
                $g.InterpolationMode = [System.Drawing.Drawing2D.InterpolationMode]::HighQualityBicubic
                $g.PixelOffsetMode = [System.Drawing.Drawing2D.PixelOffsetMode]::HighQuality
                $g.SmoothingMode = [System.Drawing.Drawing2D.SmoothingMode]::HighQuality
                $ia = New-Object System.Drawing.Imaging.ImageAttributes
                $ia.SetWrapMode([System.Drawing.Drawing2D.WrapMode]::TileFlipXY)
                $dest = New-Object System.Drawing.Rectangle(0, 0, $size, $size)
                $g.DrawImage($src, $dest, 0, 0, $src.Width, $src.Height, [System.Drawing.GraphicsUnit]::Pixel, $ia)
                $ia.Dispose()
            } finally {
                $g.Dispose()
            }

            $rect = New-Object System.Drawing.Rectangle(0, 0, $size, $size)
            $data = $bmp.LockBits($rect, [System.Drawing.Imaging.ImageLockMode]::ReadOnly, [System.Drawing.Imaging.PixelFormat]::Format32bppArgb)
            try {
                $stride = $data.Stride
                $raw = New-Object byte[] ($stride * $size)
                [System.Runtime.InteropServices.Marshal]::Copy($data.Scan0, $raw, 0, $raw.Length)
                $rgba = New-Object byte[] ($size * $size * 4)
                for ($y = 0; $y -lt $size; $y++) {
                    $row = $y * $stride
                    for ($x = 0; $x -lt $size; $x++) {
                        # GDI+ Format32bppArgb is BGRA in memory; native expects RGBA.
                        $s = $row + $x * 4
                        $d = ($y * $size + $x) * 4
                        $rgba[$d + 0] = $raw[$s + 2]
                        $rgba[$d + 1] = $raw[$s + 1]
                        $rgba[$d + 2] = $raw[$s + 0]
                        $rgba[$d + 3] = $raw[$s + 3]
                    }
                }
                [System.IO.File]::WriteAllBytes((Join-Path $rgbaOut "$key.rgba"), $rgba)
            } finally {
                $bmp.UnlockBits($data)
            }
        } finally {
            $bmp.Dispose()
        }
    } finally {
        $src.Dispose()
    }
}

$rgbaFiles = Get-ChildItem -Path $rgbaOut -Filter *.rgba
$bad = $rgbaFiles | Where-Object { $_.Length -ne ($size * $size * 4) }
if ($bad) { throw "Unexpected RGBA size for: $($bad.Name -join ', ')" }
Write-Output ("Generated {0} RGBA portraits ({1} bytes each) in {2}" -f $rgbaFiles.Count, ($size * $size * 4), $rgbaOut)
