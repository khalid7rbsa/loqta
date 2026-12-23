Add-Type -AssemblyName System.Drawing

# ───────────────────────── أدوات الرسم ─────────────────────────
function New-RoundedPath([single]$x, [single]$y, [single]$w, [single]$h, [single]$r) {
    $p = New-Object System.Drawing.Drawing2D.GraphicsPath
    $d = $r * 2
    $p.AddArc($x, $y, $d, $d, 180, 90)
    $p.AddArc($x + $w - $d, $y, $d, $d, 270, 90)
    $p.AddArc($x + $w - $d, $y + $h - $d, $d, $d, 0, 90)
    $p.AddArc($x, $y + $h - $d, $d, $d, 90, 90)
    $p.CloseFigure()
    return $p
}

function New-StarPath([single]$cx, [single]$cy, [single]$outer, [single]$inner) {
    $k = $inner * 0.22
    $pts = [System.Drawing.PointF[]]@(
        [System.Drawing.PointF]::new($cx, $cy - $outer),
        [System.Drawing.PointF]::new($cx + $k, $cy - $k),
        [System.Drawing.PointF]::new($cx + $outer, $cy),
        [System.Drawing.PointF]::new($cx + $k, $cy + $k),
        [System.Drawing.PointF]::new($cx, $cy + $outer),
        [System.Drawing.PointF]::new($cx - $k, $cy + $k),
        [System.Drawing.PointF]::new($cx - $outer, $cy),
        [System.Drawing.PointF]::new($cx - $k, $cy - $k)
    )
    $p = New-Object System.Drawing.Drawing2D.GraphicsPath
    $p.AddPolygon($pts)
    return $p
}

function C([int]$a, [int]$r, [int]$g, [int]$b) {
    return [System.Drawing.Color]::FromArgb($a, $r, $g, $b)
}

# ───────────────────────── رسم الأيقونة ─────────────────────────
function Render-Icon([int]$size) {
    $bmp = New-Object System.Drawing.Bitmap($size, $size, [System.Drawing.Imaging.PixelFormat]::Format32bppArgb)
    $g = [System.Drawing.Graphics]::FromImage($bmp)
    $g.SmoothingMode = [System.Drawing.Drawing2D.SmoothingMode]::AntiAlias
    $g.InterpolationMode = [System.Drawing.Drawing2D.InterpolationMode]::HighQualityBicubic
    $g.PixelOffsetMode = [System.Drawing.Drawing2D.PixelOffsetMode]::HighQuality
    $g.CompositingQuality = [System.Drawing.Drawing2D.CompositingQuality]::HighQuality

    # نرسم دائمًا في فضاء 1024 ثم نُصغّر
    $s = $size / 1024.0
    $g.ScaleTransform($s, $s)

    # ── الخلفية: مربع دائري بتدرّج عميق ──
    $bgRect = New-Object System.Drawing.RectangleF(32, 32, 960, 960)
    $bgPath = New-RoundedPath 32 32 960 960 220
    $bgBrush = New-Object System.Drawing.Drawing2D.LinearGradientBrush(
        $bgRect,
        (C 255 36 26 69),
        (C 255 10 12 18),
        60
    )
    $g.FillPath($bgBrush, $bgPath)

    # ── توهّج بنفسجي في المنتصف ──
    $glowPath = New-Object System.Drawing.Drawing2D.GraphicsPath
    $glowPath.AddEllipse(140, 170, 744, 744)
    $glow = New-Object System.Drawing.Drawing2D.PathGradientBrush($glowPath)
    $glow.CenterColor = C 130 139 92 246
    $glow.SurroundColors = @((C 0 139 92 246))
    $g.FillPath($glow, $glowPath)

    # ── حدّ متدرّج رفيع (بنفسجي ← سماوي) ──
    $ringRect = New-Object System.Drawing.RectangleF(36, 36, 952, 952)
    $ringPath = New-RoundedPath 36 36 952 952 216
    $ringBrush = New-Object System.Drawing.Drawing2D.LinearGradientBrush(
        $ringRect,
        (C 170 139 92 246),
        (C 170 34 211 238),
        45
    )
    $ringPen = New-Object System.Drawing.Pen($ringBrush, 5)
    $g.DrawPath($ringPen, $ringPath)

    # ── ظل الحافظة ──
    $shadowPath = New-RoundedPath 316 366 424 500 88
    $shadowBrush = New-Object System.Drawing.SolidBrush((C 90 0 0 0))
    $g.FillPath($shadowBrush, $shadowPath)

    # ── جسم الحافظة ──
    $bodyRect = New-Object System.Drawing.RectangleF(300, 330, 424, 500)
    $bodyPath = New-RoundedPath 300 330 424 500 88
    $bodyBrush = New-Object System.Drawing.Drawing2D.LinearGradientBrush(
        $bodyRect,
        (C 255 255 255 255),
        (C 255 226 223 245),
        90
    )
    $g.FillPath($bodyBrush, $bodyPath)

    # ── المشبك العلوي ──
    $tabRect = New-Object System.Drawing.RectangleF(408, 262, 208, 112)
    $tabPath = New-RoundedPath 408 262 208 112 48
    $tabBrush = New-Object System.Drawing.Drawing2D.LinearGradientBrush(
        $tabRect,
        (C 255 255 255 255),
        (C 255 232 229 250),
        90
    )
    $g.FillPath($tabBrush, $tabPath)

    $holePath = New-RoundedPath 472 296 80 44 20
    $holeBrush = New-Object System.Drawing.SolidBrush((C 255 30 20 56))
    $g.FillPath($holeBrush, $holePath)

    # ── أسطر داخل الحافظة ──
    $lineColors = New-Object System.Drawing.Drawing2D.LinearGradientBrush(
        (New-Object System.Drawing.RectangleF(372, 0, 280, 36)),
        (C 240 139 92 246),
        (C 240 34 211 238),
        0
    )
    $widths = @(280, 280, 180)
    for ($i = 0; $i -lt 3; $i++) {
        $y = 470 + $i * 78
        $lp = New-RoundedPath 372 $y $widths[$i] 36 18
        $g.FillPath($lineColors, $lp)
    }

    # ── بريق نجمة ──
    $starPath = New-StarPath 806 306 84 26
    $starRect = New-Object System.Drawing.RectangleF(722, 222, 168, 168)
    $starBrush = New-Object System.Drawing.Drawing2D.LinearGradientBrush(
        $starRect,
        (C 255 255 255 255),
        (C 220 34 211 238),
        45
    )
    $g.FillPath($starBrush, $starPath)

    $dotBrush = New-Object System.Drawing.SolidBrush((C 210 34 211 238))
    $g.FillEllipse($dotBrush, 748, 402, 22, 22)

    $g.Dispose()
    return $bmp
}

# ───────────────────────── التوليد ─────────────────────────
New-Item -ItemType Directory -Force -Path "icons" | Out-Null

# صورة كبيرة للمنصّات الأخرى
$big = Render-Icon 512
$big.Save((Join-Path (Get-Location) "icons\icon.png"), [System.Drawing.Imaging.ImageFormat]::Png)
$big.Dispose()

# نسخة من الأيقونة للواجهة
$uiAssets = Join-Path (Get-Location) "ui\assets"
New-Item -ItemType Directory -Force -Path $uiAssets | Out-Null
Copy-Item "icons\icon.png" (Join-Path $uiAssets "icon.png") -Force

$sizes = @(16, 24, 32, 48, 64, 128, 256)
$pngs = @{}
foreach ($sz in $sizes) {
    $bmp = Render-Icon $sz
    $ms = New-Object System.IO.MemoryStream
    $bmp.Save($ms, [System.Drawing.Imaging.ImageFormat]::Png)
    $pngs[$sz] = $ms.ToArray()
    $bmp.Dispose()
    $ms.Dispose()
}

# ── تجميع ICO متعدد المقاسات ──
$fs = [System.IO.File]::Create("icons\icon.ico")
$bw = New-Object System.IO.BinaryWriter($fs)
$bw.Write([UInt16]0)              # reserved
$bw.Write([UInt16]1)              # type: icon
$bw.Write([UInt16]$sizes.Count)   # count

$offset = 6 + 16 * $sizes.Count
foreach ($sz in $sizes) {
    $dim = if ($sz -ge 256) { 0 } else { $sz }
    $bw.Write([Byte]$dim)         # width
    $bw.Write([Byte]$dim)         # height
    $bw.Write([Byte]0)            # palette
    $bw.Write([Byte]0)            # reserved
    $bw.Write([UInt16]1)          # planes
    $bw.Write([UInt16]32)         # bpp
    $bw.Write([UInt32]$pngs[$sz].Length)
    $bw.Write([UInt32]$offset)
    $offset += $pngs[$sz].Length
}
foreach ($sz in $sizes) {
    $bw.Write($pngs[$sz])
}
$bw.Close()

Write-Output "icons/icon.ico + icons/icon.png created ($($sizes -join ', ') px)"
