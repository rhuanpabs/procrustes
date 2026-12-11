# Desenha o ícone do Procrustes e gera assets\procrustes.ico e assets\procrustes.png.
#
# Estilo de vaso grego de figuras negras: fundo de terracota, figuras pretas,
# detalhes "riscados" na cor do barro e setas em "branco acrescentado". No
# centro, o leito de Procrustes (uma klinē) apertado pelas duas setas: o vídeo
# tem que caber no tamanho. Embaixo, uma faixa de meandro (grega).
#
# Usa só o GDI+ do Windows. Rode de qualquer pasta:
#   powershell -File assets\icon.ps1 [-PreviewDir pasta]
param([string]$PreviewDir)

$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Drawing

$Terra1 = [System.Drawing.Color]::FromArgb(255, 0xE6, 0x8D, 0x52)
$Terra2 = [System.Drawing.Color]::FromArgb(255, 0xAE, 0x4C, 0x1A)
$Ink    = [System.Drawing.Color]::FromArgb(255, 0x22, 0x1A, 0x15)
$Incise = [System.Drawing.Color]::FromArgb(255, 0xD7, 0x78, 0x3E)
$Cream  = [System.Drawing.Color]::FromArgb(255, 0xF6, 0xE7, 0xC9)

function New-RoundedRect([single]$X, [single]$Y, [single]$W, [single]$H, [single]$R) {
    $p = New-Object System.Drawing.Drawing2D.GraphicsPath
    $d = 2 * $R
    $p.AddArc($X, $Y, $d, $d, 180, 90)
    $p.AddArc($X + $W - $d, $Y, $d, $d, 270, 90)
    $p.AddArc($X + $W - $d, $Y + $H - $d, $d, $d, 0, 90)
    $p.AddArc($X, $Y + $H - $d, $d, $d, 90, 90)
    $p.CloseFigure()
    $p
}

function New-Points([single[]]$Xy) {
    $pts = for ($i = 0; $i -lt $Xy.Count; $i += 2) { New-Object System.Drawing.PointF($Xy[$i], $Xy[$i + 1]) }
    [System.Drawing.PointF[]]$pts
}

function New-Pen($Color, [single]$Width) {
    $pen = New-Object System.Drawing.Pen($Color, $Width)
    $pen.LineJoin = [System.Drawing.Drawing2D.LineJoin]::Miter
    $pen
}

# Desenha num quadro de 256 x 256; o GDI+ escala para o tamanho pedido.
# $Small: versão simplificada até 48 px (detalhe vira borrão).
function New-Icon([int]$Size, [bool]$Small) {
    $bmp = New-Object System.Drawing.Bitmap($Size, $Size, [System.Drawing.Imaging.PixelFormat]::Format32bppArgb)
    $g = [System.Drawing.Graphics]::FromImage($bmp)
    $g.SmoothingMode = [System.Drawing.Drawing2D.SmoothingMode]::AntiAlias
    $g.PixelOffsetMode = [System.Drawing.Drawing2D.PixelOffsetMode]::HighQuality
    $g.CompositingQuality = [System.Drawing.Drawing2D.CompositingQuality]::HighQuality
    $g.Clear([System.Drawing.Color]::Transparent)
    $g.ScaleTransform($Size / 256.0, $Size / 256.0)

    $ink = New-Object System.Drawing.SolidBrush($Ink)
    $cream = New-Object System.Drawing.SolidBrush($Cream)
    $clay = New-Object System.Drawing.Drawing2D.LinearGradientBrush(
        (New-Object System.Drawing.PointF(0, 0)), (New-Object System.Drawing.PointF(0, 256)), $Terra1, $Terra2)

    if ($Small) {
        $g.FillPath($clay, (New-RoundedRect 0 0 256 256 48))
        # Leito: cabeceira, colchão e pés.
        $g.FillRectangle($ink, 64, 64, 32, 80)
        $g.FillRectangle($ink, 64, 112, 128, 32)
        $g.FillRectangle($ink, 80, 144, 16, 48)
        $g.FillRectangle($ink, 160, 144, 16, 48)
        # Setas apertando o leito dos dois lados.
        $g.FillPolygon($cream, (New-Points 56, 128, 14, 90, 14, 166))
        $g.FillPolygon($cream, (New-Points 200, 128, 242, 90, 242, 166))
    }
    else {
        $g.FillPath($clay, (New-RoundedRect 8 8 240 240 52))
        # Moldura do painel, como num vaso.
        $g.DrawPath((New-Pen $Ink 4), (New-RoundedRect 22 22 212 212 38))

        # Faixa de meandro (grega).
        $band = New-Pen $Ink 3
        $g.DrawLine($band, 44, 177, 212, 177)
        $g.DrawLine($band, 44, 207, 212, 207)
        for ($i = 0; $i -lt 7; $i++) {
            $x = 44 + $i * 24
            $g.DrawLines($band, (New-Points ($x + 3), 207, ($x + 3), 184, ($x + 20), 184, ($x + 20), 201, ($x + 9), 201, ($x + 9), 190, ($x + 15), 190))
        }

        # O leito (klinē): cabeceira com voluta, colchão, travesseiro e pés torneados.
        $incise = New-Pen $Incise 2
        $g.FillPath($ink, (New-RoundedRect 72 66 15 50 5))
        $g.FillEllipse($ink, 66.5, 53, 26, 26)
        $g.DrawEllipse($incise, 73.5, 60, 12, 12)
        $g.FillPath($ink, (New-RoundedRect 72 100 114 18 4))
        $g.FillPath($ink, (New-RoundedRect 90 88 34 13 6))
        $g.DrawLine($incise, 93, 101, 121, 101)
        $g.DrawLine($incise, 93, 110, 180, 110)
        foreach ($x in 82, 164) {
            $g.FillPolygon($ink, (New-Points $x, 118, ($x + 13), 118, ($x + 10), 139, ($x + 13), 158, $x, 158, ($x + 3), 139))
            $g.FillPath($ink, (New-RoundedRect ($x - 3) 156 19 8 2))
        }

        # Setas em "branco acrescentado" apertando o leito dos dois lados.
        $outline = New-Pen $Ink 3
        $left = New-Points 30, 100, 48, 100, 48, 87, 68, 109, 48, 131, 48, 118, 30, 118
        $right = New-Points 226, 100, 208, 100, 208, 87, 190, 109, 208, 131, 208, 118, 226, 118
        foreach ($arrow in @(, $left) + @(, $right)) {
            $g.FillPolygon($cream, $arrow)
            $g.DrawPolygon($outline, $arrow)
        }
    }
    $g.Dispose()
    $bmp
}

function Get-PngBytes($Bitmap) {
    $ms = New-Object System.IO.MemoryStream
    $Bitmap.Save($ms, [System.Drawing.Imaging.ImageFormat]::Png)
    # A vírgula impede o PowerShell de desmontar o byte[] numa lista de objetos.
    , $ms.ToArray()
}

$assets = $PSScriptRoot
$sizes = 16, 24, 32, 48, 64, 128, 256
$pngs = @{}
foreach ($s in $sizes) {
    $bmp = New-Icon $s ($s -le 48)
    $pngs[$s] = [byte[]](Get-PngBytes $bmp)
    if ($PreviewDir) { [System.IO.File]::WriteAllBytes((Join-Path $PreviewDir "icon-$s.png"), $pngs[$s]) }
    $bmp.Dispose()
}

# .ico com uma imagem PNG por tamanho (aceito pelo Windows desde o Vista).
$ms = New-Object System.IO.MemoryStream
$w = New-Object System.IO.BinaryWriter($ms)
$w.Write([UInt16]0); $w.Write([UInt16]1); $w.Write([UInt16]$sizes.Count)
$offset = 6 + 16 * $sizes.Count
foreach ($s in $sizes) {
    $dim = if ($s -ge 256) { 0 } else { $s }
    $w.Write([byte]$dim); $w.Write([byte]$dim); $w.Write([byte]0); $w.Write([byte]0)
    $w.Write([UInt16]1); $w.Write([UInt16]32)
    $w.Write([UInt32]$pngs[$s].Length); $w.Write([UInt32]$offset)
    $offset += $pngs[$s].Length
}
foreach ($s in $sizes) { $w.Write($pngs[$s]) }
$w.Flush()
[System.IO.File]::WriteAllBytes((Join-Path $assets 'procrustes.ico'), $ms.ToArray())
[System.IO.File]::WriteAllBytes((Join-Path $assets 'procrustes.png'), $pngs[256])
Write-Output "procrustes.ico ($($sizes -join ', ') px) e procrustes.png (256 px) gerados em $assets"
