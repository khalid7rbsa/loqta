Add-Type -AssemblyName System.Drawing

# أيقونة منطقة الإشعارات مشتقة من أيقونة التطبيق نفسها (مصدر واحد للهوية)
$srcPath = Join-Path (Get-Location) "icons\icon.png"
if (-not (Test-Path $srcPath)) {
    Write-Error "icons/icon.png غير موجود. شغّل scripts\make-icon.ps1 أولًا."
    exit 1
}

$src = [System.Drawing.Image]::FromFile($srcPath)
$size = 64
$bmp = New-Object System.Drawing.Bitmap($size, $size, [System.Drawing.Imaging.PixelFormat]::Format32bppArgb)
$g = [System.Drawing.Graphics]::FromImage($bmp)
$g.InterpolationMode = [System.Drawing.Drawing2D.InterpolationMode]::HighQualityBicubic
$g.SmoothingMode = [System.Drawing.Drawing2D.SmoothingMode]::AntiAlias
$g.PixelOffsetMode = [System.Drawing.Drawing2D.PixelOffsetMode]::HighQuality
$g.CompositingQuality = [System.Drawing.Drawing2D.CompositingQuality]::HighQuality
$g.Clear([System.Drawing.Color]::Transparent)
$g.DrawImage($src, 0, 0, $size, $size)
$g.Dispose()
$src.Dispose()

$bmp.Save((Join-Path (Get-Location) "icons\tray.png"), [System.Drawing.Imaging.ImageFormat]::Png)

# نسخة خام RGBA لتضمينها داخل التطبيق مباشرة
$raw = New-Object System.IO.MemoryStream
for ($y = 0; $y -lt $bmp.Height; $y++) {
    for ($x = 0; $x -lt $bmp.Width; $x++) {
        $c = $bmp.GetPixel($x, $y)
        $raw.WriteByte($c.R); $raw.WriteByte($c.G); $raw.WriteByte($c.B); $raw.WriteByte($c.A)
    }
}
[System.IO.File]::WriteAllBytes((Join-Path (Get-Location) "icons\tray.rgba"), $raw.ToArray())
$bmp.Dispose()

Write-Output "icons/tray.png + icons/tray.rgba created from the app icon ($size x $size)"
