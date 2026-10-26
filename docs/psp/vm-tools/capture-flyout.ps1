#requires -Version 5.1
<#
  Capture one menu flyout from a running guest, verified.

  Keyboard-only driving of a Win32 menu bar loses the odd keystroke, so every
  capture is checked: after navigating (F10 -> Right x (menu-1) -> Down ->
  Down x (item-1) -> Right) the screenshot is decoded and the fraction of white
  pixels in the flyout region is measured. A menu or flyout is white; the
  canvas is grey, so a low fraction means the sequence went astray and it is
  retried with slower timing.

  Example:
    .\capture-flyout.ps1 -MenuIndex 5 -ItemIndex 2 -Shot menu-05-effects-blur.png
#>
[CmdletBinding()]
param(
    [Parameter(Mandatory = $true)] [int] $MenuIndex,
    [Parameter(Mandatory = $true)] [int] $ItemIndex,
    [Parameter(Mandatory = $true)] [string] $Shot,
    [string] $VmName = 'Windows XP',
    [int] $Attempts = 4,
    [double] $MinWhiteFraction = 0.06,
    [string] $VBoxManage = 'C:\Program Files\Oracle\VirtualBox\VBoxManage.exe'
)

$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Drawing

function Send {
    param([string[]] $Bytes)
    $out = & $VBoxManage controlvm $VmName keyboardputscancode @Bytes 2>&1
    if ($LASTEXITCODE -ne 0) { throw "keyboardputscancode $($Bytes -join ' ') failed: $out" }
    Start-Sleep -Milliseconds 80
}

function Tap([string[]] $make, [string[]] $break, [int] $settle) {
    Send $make
    Send $break
    Start-Sleep -Milliseconds $settle
}

$esc      = @(, @('01'))       # placeholder, replaced below
$keys = @{
    'esc'   = @(@('01'), @('81'))
    'f10'   = @(@('44'), @('c4'))
    'right' = @(@('e0', '4d'), @('e0', 'cd'))
    'down'  = @(@('e0', '50'), @('e0', 'd0'))
}

function TapKey([string] $name, [int] $settle) {
    Tap $keys[$name][0] $keys[$name][1] $settle
}

function Question-White([string] $path) {
    $bmp = [System.Drawing.Bitmap]::FromFile($path)
    try {
        # Flyout region: right of the menu column, below the toolbar.
        $x0 = 280; $x1 = [Math]::Min($bmp.Width - 1, 760)
        $y0 = 40;  $y1 = [Math]::Min($bmp.Height - 1, 690)
        $white = 0; $total = 0
        for ($y = $y0; $y -le $y1; $y += 3) {
            for ($x = $x0; $x -le $x1; $x += 3) {
                $p = $bmp.GetPixel($x, $y)
                $total++
                if ($p.R -gt 235 -and $p.G -gt 235 -and $p.B -gt 235) { $white++ }
            }
        }
        if ($total -eq 0) { return 0.0 }
        return [double] $white / [double] $total
    } finally { $bmp.Dispose() }
}

$tmp = Join-Path $env:TEMP 'flyout-check.png'
$ok = $false
for ($attempt = 1; $attempt -le $Attempts -and -not $ok; $attempt++) {
    $settle = 350 + 250 * ($attempt - 1)
    TapKey 'esc' $settle; TapKey 'esc' $settle; TapKey 'esc' $settle
    TapKey 'f10' $settle
    for ($i = 1; $i -lt $MenuIndex; $i++) { TapKey 'right' $settle }
    TapKey 'down' $settle
    for ($i = 1; $i -lt $ItemIndex; $i++) { TapKey 'down' $settle }
    TapKey 'right' ($settle + 300)
    Start-Sleep -Milliseconds 400
    & $VBoxManage controlvm $VmName screenshotpng $tmp | Out-Null
    $fraction = Question-White $tmp
    Write-Verbose "attempt $attempt white fraction $fraction"
    if ($fraction -ge $MinWhiteFraction) { $ok = $true }
}
Copy-Item $tmp $Shot -Force
TapKey 'esc' 250; TapKey 'esc' 250
if (-not $ok) {
    Write-Error "no flyout after $Attempts attempts (white fraction $fraction); screenshot saved to $Shot"
    exit 2
}
Write-Host "captured $Shot (white fraction $fraction)"

