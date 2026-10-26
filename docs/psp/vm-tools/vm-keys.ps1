#requires -Version 5.1
<#
  Host-side driver for the reference VMs: send key chords and type text into a
  guest, then take a screenshot. No Guest Additions, no in-guest agent -- just
  VBoxManage (see docs/psp/vm-plan.md sections 6.0 and 11.3).

  `keyboardputscancode` takes BYTES AS SEPARATE ARGUMENTS: `2a 18` (Shift held
  while G is pressed) is two argv entries. A single string "2a18" or "2a 18" is
  rejected by VBoxManage.

  Chords: "alt+f", "ctrl+n", "ctrl+shift+s", or a named key on its own:
  enter esc tab space backspace delete home end up down left right f8

  Examples:
    .\vm-keys.ps1 -Keys "alt+f"
    .\vm-keys.ps1 -Keys "down","down","right"
    .\vm-keys.ps1 -Text "hello"
    .\vm-keys.ps1 -Keys "alt+f" -Shot "docs\psp\reference\psp7-ui\menu-01-file.png"
#>
[CmdletBinding()]
param(
    [string] $VmName = 'psp7-win2000',
    [string[]] $Keys = @(),
    [string] $Text = '',
    [string] $Shot = '',
    [int] $DelayMs = 260,
    [string] $VBoxManage = 'C:\Program Files\Oracle\VirtualBox\VBoxManage.exe'
)

$ErrorActionPreference = 'Stop'

function Invoke-Bytes {
    param([string[]] $Bytes)
    $out = & $VBoxManage controlvm $VmName keyboardputscancode @Bytes 2>&1
    if ($LASTEXITCODE -ne 0) { throw "keyboardputscancode $($Bytes -join ' ') failed: $out" }
    Start-Sleep -Milliseconds 70
}

function Hex([int] $code) { '{0:x2}' -f $code }

$plain = @{
    '1' = 0x02; '2' = 0x03; '3' = 0x04; '4' = 0x05; '5' = 0x06; '6' = 0x07; '7' = 0x08; '8' = 0x09; '9' = 0x0a; '0' = 0x0b
    '-' = 0x0c; '=' = 0x0d; '[' = 0x1a; ']' = 0x1b; ';' = 0x27; "'" = 0x28; '`' = 0x29; '\' = 0x2b
    ',' = 0x33; '.' = 0x34; '/' = 0x35; ' ' = 0x39
    'q' = 0x10; 'w' = 0x11; 'e' = 0x12; 'r' = 0x13; 't' = 0x14; 'y' = 0x15; 'u' = 0x16; 'i' = 0x17; 'o' = 0x18; 'p' = 0x19
    'a' = 0x1e; 's' = 0x1f; 'd' = 0x20; 'f' = 0x21; 'g' = 0x22; 'h' = 0x23; 'j' = 0x24; 'k' = 0x25; 'l' = 0x26
    'z' = 0x2c; 'x' = 0x2d; 'c' = 0x2e; 'v' = 0x2f; 'b' = 0x30; 'n' = 0x31; 'm' = 0x32
}
$shifted = @{
    '!' = '1'; '@' = '2'; '#' = '3'; '$' = '4'; '%' = '5'; '^' = '6'; '&' = '7'; '*' = '8'; '(' = '9'; ')' = '0'
    '_' = '-'; '+' = '='; '{' = '['; '}' = ']'; ':' = ';'; '"' = "'"; '~' = '`'; '|' = '\'
    '<' = ','; '>' = '.'; '?' = '/'
}

# Named keys: @(make bytes, break bytes).
$named = @{
    'enter'     = @( @('1c'), @('9c') )
    'esc'       = @( @('01'), @('81') )
    'tab'       = @( @('0f'), @('8f') )
    'space'     = @( @('39'), @('b9') )
    'backspace' = @( @('0e'), @('8e') )
    'delete'    = @( @('e0', '53'), @('e0', 'd3') )
    'home'      = @( @('e0', '47'), @('e0', 'c7') )
    'end'       = @( @('e0', '4f'), @('e0', 'cf') )
    'up'        = @( @('e0', '48'), @('e0', 'c8') )
    'down'      = @( @('e0', '50'), @('e0', 'd0') )
    'left'      = @( @('e0', '4b'), @('e0', 'cb') )
    'right'     = @( @('e0', '4d'), @('e0', 'cd') )
    'f8'        = @( @('42'), @('c2') )
    'f10'       = @( @('44'), @('c4') )
    'f12'       = @( @('58'), @('d8') )
    'apps'      = @( @('e0', '5d'), @('e0', 'dd') )
}
$modifiers = @{ 'ctrl' = 0x1d; 'shift' = 0x2a; 'alt' = 0x38 }

function TapText([string] $char) {
    $isShift = $false
    $base = $char
    if ($char -cmatch '[A-Z]') { $isShift = $true; $base = $char.ToLower() }
    elseif ($shifted.ContainsKey($char)) { $isShift = $true; $base = $shifted[$char] }
    if (-not $plain.ContainsKey($base)) { throw "No scancode mapping for '$char'." }
    $code = [int] $plain[$base]
    if ($isShift) {
        Invoke-Bytes @('2a', (Hex $code))
        Invoke-Bytes @((Hex ($code -bor 0x80)), 'aa')
    } else {
        Invoke-Bytes @((Hex $code))
        Invoke-Bytes @((Hex ($code -bor 0x80)))
    }
    Start-Sleep -Milliseconds $DelayMs
}

function TapChord([string] $chord) {
    $parts = $chord.ToLower().Split('+')
    $key = $parts[-1]
    $modNames = @()
    if ($parts.Count -gt 1) { $modNames = $parts[0..($parts.Count - 2)] }

    if ($modNames.Count -eq 0 -and $modifiers.ContainsKey($key)) {
        # A bare modifier: press and release it (Alt activates the menu bar).
        Invoke-Bytes @((Hex ([int] $modifiers[$key])))
        Invoke-Bytes @((Hex (([int] $modifiers[$key]) -bor 0x80)))
        Start-Sleep -Milliseconds $DelayMs
        return
    }

    if ($named.ContainsKey($key)) {
        $keyMake = $named[$key][0]
        $keyBreak = $named[$key][1]
    } elseif ($key.Length -eq 1 -and $plain.ContainsKey($key)) {
        $code = [int] $plain[$key]
        $keyMake = @((Hex $code))
        $keyBreak = @((Hex ($code -bor 0x80)))
    } else {
        throw "Unknown key '$key' in '$chord'."
    }

    $modMake = @()
    $modBreak = @()
    foreach ($m in $modNames) {
        if (-not $modifiers.ContainsKey($m)) { throw "Unknown modifier '$m' in '$chord'." }
        $mc = [int] $modifiers[$m]
        $modMake += Hex $mc
        $modBreak = @((Hex ($mc -bor 0x80))) + $modBreak
    }

    Invoke-Bytes ($modMake + $keyMake)
    Invoke-Bytes ($keyBreak + $modBreak)
    Start-Sleep -Milliseconds $DelayMs
}

# Accept both `-Keys a,b` (one string when invoked with -File) and `-Keys a -Keys b`.
foreach ($chord in (($Keys -join ',').Split(','))) {
    $c = $chord.Trim()
    if ($c) { TapChord $c }
}
if ($Text) { foreach ($ch in $Text.ToCharArray()) { TapText ([string] $ch) } }
if ($Shot) {
    & $VBoxManage controlvm $VmName screenshotpng $Shot | Out-Null
    if ($LASTEXITCODE -ne 0) { throw "screenshotpng failed for '$Shot'" }
}
