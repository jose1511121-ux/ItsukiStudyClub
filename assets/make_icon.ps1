Add-Type -AssemblyName System.Drawing

# Builds the app icon from the official public Itsuki Study Club icon
# (https://itsukistudyclub.com/site/icons/icon-192.png, fetched to assets/logo-192.png).
$outDir = Split-Path -Parent $MyInvocation.MyCommand.Path
$src    = Join-Path $outDir "logo-192.png"
$sizes  = @(16, 24, 32, 48, 64, 128, 256)

if (-not (Test-Path $src)) { throw "Missing $src" }
$original = [System.Drawing.Image]::FromFile($src)

function New-LogoBitmap([int]$size) {
    $bmp = New-Object System.Drawing.Bitmap($size, $size, [System.Drawing.Imaging.PixelFormat]::Format32bppArgb)
    $g = [System.Drawing.Graphics]::FromImage($bmp)
    $g.SmoothingMode = [System.Drawing.Drawing2D.SmoothingMode]::HighQuality
    $g.InterpolationMode = [System.Drawing.Drawing2D.InterpolationMode]::HighQualityBicubic
    $g.PixelOffsetMode = [System.Drawing.Drawing2D.PixelOffsetMode]::HighQuality
    $g.CompositingQuality = [System.Drawing.Drawing2D.CompositingQuality]::HighQuality
    $attr = New-Object System.Drawing.Imaging.ImageAttributes
    $attr.SetWrapMode([System.Drawing.Drawing2D.WrapMode]::TileFlipXY)
    $dest = New-Object System.Drawing.Rectangle(0, 0, $size, $size)
    $g.DrawImage($original, $dest, 0, 0, $original.Width, $original.Height, [System.Drawing.GraphicsUnit]::Pixel, $attr)
    $attr.Dispose(); $g.Dispose()
    return $bmp
}

# --- multi-size ICO (PNG-compressed frames, supported since Vista) ---
$pngs = @()
foreach ($s in $sizes) {
    $bmp = New-LogoBitmap $s
    $ms = New-Object System.IO.MemoryStream
    $bmp.Save($ms, [System.Drawing.Imaging.ImageFormat]::Png)
    $pngs += ,@($s, $ms.ToArray())
    $bmp.Dispose(); $ms.Dispose()
}

$icoPath = Join-Path $outDir "icon.ico"
$fs = [System.IO.File]::Create($icoPath)
$bw = New-Object System.IO.BinaryWriter($fs)
$bw.Write([UInt16]0)
$bw.Write([UInt16]1)
$bw.Write([UInt16]$pngs.Count)
$offset = 6 + 16 * $pngs.Count
foreach ($p in $pngs) {
    $s = $p[0]; $data = $p[1]
    $bw.Write([Byte]($(if ($s -ge 256) { 0 } else { $s })))
    $bw.Write([Byte]($(if ($s -ge 256) { 0 } else { $s })))
    $bw.Write([Byte]0)
    $bw.Write([Byte]0)
    $bw.Write([UInt16]1)
    $bw.Write([UInt16]32)
    $bw.Write([UInt32]$data.Length)
    $bw.Write([UInt32]$offset)
    $offset += $data.Length
}
foreach ($p in $pngs) { $bw.Write($p[1]) }
$bw.Flush(); $bw.Dispose(); $fs.Dispose()

# --- raw RGBA of the 256px icon for the runtime window icon ---
$big = New-LogoBitmap 256
$rect = New-Object System.Drawing.Rectangle(0, 0, 256, 256)
$data = $big.LockBits($rect, [System.Drawing.Imaging.ImageLockMode]::ReadOnly, [System.Drawing.Imaging.PixelFormat]::Format32bppArgb)
$raw = New-Object byte[] ($data.Stride * 256)
[System.Runtime.InteropServices.Marshal]::Copy($data.Scan0, $raw, 0, $raw.Length)
$big.UnlockBits($data)
# BGRA -> RGBA
$rgba = New-Object byte[] (256 * 256 * 4)
for ($i = 0; $i -lt $raw.Length; $i += 4) {
    $rgba[$i]     = $raw[$i + 2]
    $rgba[$i + 1] = $raw[$i + 1]
    $rgba[$i + 2] = $raw[$i]
    $rgba[$i + 3] = $raw[$i + 3]
}
[System.IO.File]::WriteAllBytes((Join-Path $outDir "icon_256.rgba"), $rgba)
$big.Save((Join-Path $outDir "icon-preview-256.png"), [System.Drawing.Imaging.ImageFormat]::Png)
$big.Dispose(); $original.Dispose()

"source: $src"
"icon.ico -> $((Get-Item $icoPath).Length) bytes"
"icon_256.rgba -> $((Get-Item (Join-Path $outDir 'icon_256.rgba')).Length) bytes"
