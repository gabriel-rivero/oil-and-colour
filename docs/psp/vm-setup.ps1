#requires -Version 5.1
<#
.SYNOPSIS
  Create the PSP 7.04 reference VM (Windows 2000 Professional SP4) per docs/psp/vm-plan.md.

.DESCRIPTION
  Idempotent and non-destructive: it creates the VM only if it does not exist, and never deletes
  anything. Media are expected in docs/psp/reference/vm/ (gitignored) as recorded in
  docs/psp/vm-images.md.

  Settings follow docs/psp/vm-plan.md sections 5 and 11. The values below are the ones validated on
  this host; the two that matter most:

    * 1 CPU. With 2 CPUs text-mode setup still installs the *uniprocessor* kernel and the first GUI
      boot dies with STOP c0000249 (STATUS_IMAGE_MP_UP_MISMATCH).
    * IOAPIC on. The ACPI HAL it installs will not boot with the IOAPIC off (hangs at the
      "Starting Windows..." splash).

  The guest install itself is interactive (licence, partition, product key) and is not automated.

.EXAMPLE
  .\vm-setup.ps1                        # create the VM and boot the Windows 2000 CD
.EXAMPLE
  .\vm-setup.ps1 -BootFromDisk          # after text-mode setup: stop booting the CD, else a stray
                                        # keypress during automation re-enters setup
.EXAMPLE
  .\vm-setup.ps1 -AttachPspIso          # also mount the PSP 7.04 ISO as a second CD (post-install)
.EXAMPLE
  .\vm-setup.ps1 -CreateShareDisk       # add the 1 GB VHD share disk (post-install)
#>
[CmdletBinding()]
param(
    [string] $VmName = 'psp7-win2000',
    [string] $BaseFolder = 'D:\vm',
    # Resolved below: $PSScriptRoot is not available in a param default on PowerShell 5.1.
    [string] $IsoDir = '',
    [int]    $MemoryMB = 1024,
    [int]    $Cpus = 1,
    [int]    $DiskMB = 8192,
    [int]    $ShareMB = 1024,
    [string] $VBoxManage = 'C:\Program Files\Oracle\VirtualBox\VBoxManage.exe',
    [switch] $AttachPspIso,
    [switch] $CreateShareDisk,
    [switch] $BootFromDisk
)

$ErrorActionPreference = 'Stop'

function Invoke-VBox {
    param([Parameter(ValueFromRemainingArguments = $true)] [string[]] $Args)
    & $VBoxManage @Args
    if ($LASTEXITCODE -ne 0) { throw "VBoxManage $($Args -join ' ') failed with exit code $LASTEXITCODE" }
}

if (-not (Test-Path $VBoxManage)) { throw "VBoxManage not found at '$VBoxManage'. Install VirtualBox or pass -VBoxManage." }

if (-not $IsoDir) {
    $scriptDir = Split-Path -Parent $MyInvocation.MyCommand.Path
    $IsoDir = Join-Path $scriptDir 'reference\vm'
}

$win2k = Join-Path $IsoDir 'Win2kProSP4en-US.iso'
$pspIso = Join-Path $IsoDir 'PSP704_AE.iso'
if (-not (Test-Path $win2k)) { throw "Windows 2000 ISO missing: $win2k (see docs/psp/vm-images.md)" }
if ($AttachPspIso -and -not (Test-Path $pspIso)) { throw "PSP ISO missing: $pspIso (see docs/psp/vm-images.md)" }

$diskDir = Join-Path $BaseFolder $VmName
$guestDisk = Join-Path $diskDir "$VmName.vdi"
$shareDisk = Join-Path $diskDir 'share.vhd'

$existing = (& $VBoxManage list vms) -match [regex]::Escape("`"$VmName`"")
if ($existing) {
    Write-Host "VM '$VmName' already exists; leaving it alone. Settings and media are unchanged."
    Invoke-VBox showvminfo $VmName --machinereadable | Select-String -Pattern '^(VMState|memory|cpucount|ostype|SATA|IDE)' | ForEach-Object { $_.Line }
} else {
    Write-Host "Creating VM '$VmName' in '$BaseFolder' ..."
    New-Item -ItemType Directory -Force -Path $diskDir | Out-Null

    Invoke-VBox createvm --name $VmName --ostype Windows2000 --basefolder $BaseFolder --register
    Invoke-VBox modifyvm $VmName `
        --memory $MemoryMB --cpus $Cpus --ioapic on `
        --vram 32 --graphicscontroller vboxvga --accelerate3d off `
        --firmware bios --boot1 dvd --boot2 disk --boot3 none --boot4 none `
        --nic1 nat --audio-enabled off --usb off `
        --mouse ps2 --keyboard ps2 `
        --nestedpaging off

    # IDE rather than SATA: Windows 2000 setup has native PIIX4 drivers, SATA needs a floppy.
    Invoke-VBox storagectl $VmName --name IDE --add ide --controller PIIX4 --bootable on

    if (-not (Test-Path $guestDisk)) {
        Invoke-VBox createmedium disk --filename $guestDisk --size $DiskMB --format VDI --variant Standard
    }
    Invoke-VBox storageattach $VmName --storagectl IDE --port 0 --device 0 --type hdd --medium $guestDisk
    Invoke-VBox storageattach $VmName --storagectl IDE --port 1 --device 0 --type dvddrive --medium $win2k

    Write-Host "VM created. Windows 2000 install media mounted as the only CD."
}

if ($AttachPspIso) {
    Invoke-VBox storageattach $VmName --storagectl IDE --port 0 --device 1 --type dvddrive --medium $pspIso
    Write-Host "PSP 7.04 ISO mounted as the second CD (primary slave)."
    Write-Host "Note: Windows 2000 setup cannot use a slave-only CD, so mount this after setup finishes."
}

if ($CreateShareDisk) {
    if (-not (Test-Path $shareDisk)) {
        Invoke-VBox createmedium disk --filename $shareDisk --size $ShareMB --format VHD --variant Standard
        Write-Host "Share disk created: $shareDisk (FAT32-format it in the guest as drive D:)."
    }
    Invoke-VBox storageattach $VmName --storagectl IDE --port 1 --device 1 --type hdd --medium $shareDisk
    Write-Host "Share disk attached as secondary slave. Host-side access:"
    Write-Host "  Dismount-DiskImage -ImagePath '$shareDisk'; Mount-DiskImage -ImagePath '$shareDisk'"
    Write-Host "Detach it from the VM first (storageattach ... --medium none), or the host mount will fail."
}

if ($BootFromDisk) {
    Invoke-VBox modifyvm $VmName --boot1 disk --boot2 none --boot3 none --boot4 none
    Write-Host 'Boot order: disk only. The CD stays attached but is no longer bootable, so a stray'
    Write-Host 'keypress during automation cannot drop back into text-mode setup.'
}

Write-Host ''
Write-Host 'Next steps (docs/psp/vm-plan.md sections 5-11):'
Write-Host "  Start-Process '$VBoxManage' -ArgumentList 'startvm','$VmName'   # GUI, interactive install"
Write-Host '  before the first GUI-phase boot (after text mode copies files):'
Write-Host "      .\vm-setup.ps1 -BootFromDisk"
Write-Host "  snapshot after install:  VBoxManage snapshot $VmName take clean-install"
Write-Host "  host-side capture:       VBoxManage controlvm $VmName screenshotpng <out.png>"
