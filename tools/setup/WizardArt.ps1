# SPDX-License-Identifier: MPL-2.0
# Draw the installer's two DPI-independent timeline panels from Studio's brand assets.
param([Parameter(Mandatory)][string]$Destination)
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Drawing
$brand = (Resolve-Path -LiteralPath "$PSScriptRoot\..\..\assets").Path

function Write-StudioPanel([bool]$Dark) {
    $palette = if ($Dark) {
        @('#121316','#24262D','#30333D','#153B3B','#69DBCF','#FF805F','#9385D5','#4C515B','#F4F4F5')
    } else {
        @('#F2F3F6','#E4E6EB','#D8DCE4','#D5EFEC','#147771','#C93D1C','#7763BF','#BAC1CC','#363B46')
    }
    $brush = foreach ($hex in $palette) {
        [Drawing.SolidBrush]::new([Drawing.ColorTranslator]::FromHtml($hex))
    }
    $logo = if ($Dark) { 'Rekala-Studio-on-dark.png' } else { 'Rekala-Studio.png' }
    $output = if ($Dark) { 'Timeline-dark.png' } else { 'Timeline-light.png' }
    $mark = [Drawing.Image]::FromFile((Join-Path $brand $logo))
    $bitmap = [Drawing.Bitmap]::new(656,1256)
    $g = [Drawing.Graphics]::FromImage($bitmap)
    try {
        $g.ScaleTransform(2,2)
        $g.SmoothingMode = [Drawing.Drawing2D.SmoothingMode]::AntiAlias
        $g.InterpolationMode = [Drawing.Drawing2D.InterpolationMode]::HighQualityBicubic
        $g.Clear($brush[0].Color)
        $g.DrawImage($mark, [single]34, [single]205, [single]260, [single](260*$mark.Height/$mark.Width))

        # The track edges continue past the panel so the native wizard can resize.
        $g.FillRectangle($brush[7],0,353,328,1)
        for ($n=0; $n -le 26; $n++) {
            $h = if ($n % 5 -eq 0) { 14 } else { 6 }
            $g.FillRectangle($brush[7],9+$n*13,353-$h,1,$h)
        }
        $g.FillRectangle($brush[2],-1,366,60,42)
        $g.FillRectangle($brush[3],63,366,191,42)
        $g.FillRectangle($brush[2],258,366,72,42)
        $g.FillRectangle($brush[4],63,366,191,3)
        $g.FillRectangle($brush[1],-1,412,151,21)
        $g.FillRectangle($brush[1],154,412,178,21)
        $g.FillRectangle($brush[6],154,412,178,3)
        $g.FillRectangle($brush[7],0,458,328,1)
        foreach ($x in @(28,109,196,290)) {
            $g.FillPolygon($brush[6],[Drawing.Point[]]@(
                [Drawing.Point]::new($x,451), [Drawing.Point]::new($x+7,458),
                [Drawing.Point]::new($x,465), [Drawing.Point]::new($x-7,458)))
        }
        $g.FillRectangle($brush[3],-1,486,330,81)
        for($n=0; $n -lt 85; $n++) {
            $signal = (0.14+0.82*[Math]::Pow([Math]::Sin(0.093*$n-0.3),2))
            $peak = 3+[int](32*$signal*(0.38+0.62*[Math]::Abs([Math]::Sin(4.62*$n+0.21*$n*$n))))
            $g.FillRectangle($brush[4],$n*4,526-$peak,2,2*$peak)
        }
        $g.FillRectangle($brush[5],195,330,2,299)
        $g.FillPolygon($brush[5],[Drawing.Point[]]@(
            [Drawing.Point]::new(196,317), [Drawing.Point]::new(208,329),
            [Drawing.Point]::new(196,341), [Drawing.Point]::new(184,329)))
        $bitmap.Save((Join-Path $Destination $output),[Drawing.Imaging.ImageFormat]::Png)
    } finally {
        $g.Dispose()
        $bitmap.Dispose()
        $mark.Dispose()
        foreach ($b in $brush) { $b.Dispose() }
    }
}

Write-StudioPanel $false
Write-StudioPanel $true
