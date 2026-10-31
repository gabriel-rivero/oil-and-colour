# PSP 7 reference VM: plan and capture protocol

Goal: get an **authoritative** PSP 7.04 running on this machine, so the menu tree, dialogs, tool
bars, palettes and file formats are observed rather than guessed. Everything we write stays
clean-room (D-rules in `docs/psp/VISION.md`): we copy *labels, layout and behaviour*, never
artwork, icons, palettes as assets, or code.

Status 2026-10-25: **the reference guest is Windows XP, not Windows 2000**, and PSP 7.04 is
installed in it (`psp7-installed` snapshot) with the first menu capture pass done -- see section 12.
The Windows 2000 attempt described in section 11 got through setup but its GUI phase loops instead
of finishing; it is kept only as a record of what not to do.

Status 2026-10-22: **host ready, guest installing.** SVM is on and VirtualBox 7.2.22 boots VMs
with hardware acceleration (verified with a throwaway headless VM). The VM is created by
`docs/psp/vm-setup.ps1` (idempotent: `-AttachPspIso` for the PSP CD, `-CreateShareDisk` for the
fallback share disk); Windows 2000 SP4 was installing on 2026-10-22. The install media are recorded
with hashes in `docs/psp/vm-images.md`.

---

## 1. Host state (verified 2026-10-21)

| Item | Value | Consequence |
|---|---|---|
| OS | Windows 11 Home 10.0.26300 | Home edition: no Hyper-V. |
| CPU | AMD Ryzen 9 5900XT, 16C/32T | Plenty for a VM. |
| RAM | 40 GB | 1–2 GB guest is trivial. |
| Free disk | C: 510 GB, D: 641 GB | D: for images and disks. |
| Smart App Control | off (2026-10-21) | Locally built binaries run. |
| VBS / Device Guard | off | No hypervisor contention. |
| **Firmware virtualization** | **`Virtualization Enabled In Firmware: Yes`** (2026-10-22) | **VirtualBox runs with AMD-V.** |
| Installed hypervisors | VirtualBox 7.2.22 (2026-10-21) | Route A chosen; QEMU is not needed. |

The 2026-10-21 finding was `VM Monitor Mode Extensions: Yes` with `Virtualization Enabled In
Firmware: No` -- the CPU could do it, SVM was disabled in UEFI. Gabriel enabled it on 2026-10-22;
`VBoxManage list hostinfo` now reports `Processor supports HW virtualization: yes` (with nested
paging and unrestricted guest), and a scratch headless VM booted and powered off cleanly, so AMD-V
is live rather than merely reported.

---

## 2. Two routes

### Route A: enable SVM, then VirtualBox (recommended) -- **taken; steps 1-3 done**

1. ~~Reboot into UEFI/BIOS, enable **SVM Mode** (AMD-V)~~ **Done 2026-10-22.**
2. ~~Confirm in Windows: `systeminfo` reports `Virtualization Enabled In Firmware: Yes`~~ **Done.**
3. ~~`winget install Oracle.VirtualBox`~~ **Done 2026-10-21** (7.2.22).

Fast path: near-native guest speed, snapshots, shared folders, easy screenshots from the host.
Cost: one reboot and a BIOS visit.

### Route B: QEMU with TCG (no reboot, no BIOS)

`winget install SoftwareFreedomConservancy.QEMU` (11.1.0 available here), then run the guest in
pure software emulation (`-accel tcg`). No firmware changes.

Slow but usable: menu work and screenshots are fine; painting/performance tests are not. Expect a
Windows 2000 install to take 30–60 minutes instead of ~10.

**Recommendation:** Route A. The VM will be used repeatedly (corpus, dialogs, menu re-checks), and
TCG turns every one of those sessions into a slog. If a BIOS visit is impossible, Route B works.

---

## 3. Guest OS

**Windows 2000 Professional SP4** — recommended:

- PSP 7.04 supports 95/98/ME/NT4/2000/XP; 2000 is the sweet spot (NT kernel, no 9x driver circus,
  no XP activation).
- Classic grey Win32 widgets, which is the chrome PSP's UI was designed against.
- QEMU and VirtualBox both drive it with stock IDE + standard VGA; no guest additions needed for
  our purposes.

Windows 98SE is the alternative if the authentic 1999 look matters (fonts and menu metrics differ
slightly from 2000). Decide before installing: switching guests later costs the whole setup.

Guest settings: **1024×768, 16-bit colour** (PSP 7's era default), 96 DPI, Windows Classic theme,
no wallpaper, no screensaver, no power management. This makes screenshots comparable across
sessions.

---

## 4. Images to obtain (not committed, never redistributed)

| What | Source | Notes |
|---|---|---|
| PSP 7.04 10th Anniversary | archive.org item **`psp-704-ae`** (ISO + bin/cue); mirror **`jasc-paint-shop-pro-704`** | The 7.04 build is the one D2 pins as the behavioural spec. |
| Windows 2000 Pro SP4 | WinWorld / archive.org | Needs a licence that covers your use. |
| Optional: Windows 98SE | WinWorld | Only if we go for the 9x look. |

Local layout (gitignored):

```
docs/psp/reference/vm/            install ISOs
docs/psp/reference/vm/disks/      qcow2/vdi disks
docs/psp/reference/psp7-ui/       screenshots captured from the guest
```

Verify the ISO opens and the installer runs before building anything on top of it. Record the file
name, size and sha256 of each image in `docs/psp/vm-images.md` (committed; the image directory
itself is gitignored, so a manifest stored inside it would never reach the repo) so the setup is
reproducible and we can prove later which build the observations came from.

---

## 5. VirtualBox settings (Route A)

| Setting | Value | Why |
|---|---|---|
| Type/version | Microsoft Windows / Windows 2000 (or XP) | Sensible defaults for IDE + VGA. |
| RAM | 1024 MB | Comfortable; PSP 7 needs little. |
| CPUs | **1** | Validated, not a preference: with 2 CPUs text-mode setup still installs the uniprocessor kernel and the first GUI boot dies with `STOP: c0000249` (`STATUS_IMAGE_MP_UP_MISMATCH`). Section 11. |
| IOAPIC | **on** | The ACPI HAL setup installs needs it; with it off the guest hangs at the "Starting Windows..." splash. Section 11. |
| Chipset / IDE | i440FX + PIIX4; disk on IDE 0:0, CD on 1:0 | Windows 2000 has native PIIX4 drivers; SATA would need a driver floppy at setup time. |
| Disk | 8 GB VDI, dynamically allocated, on D: | Room for PSP + samples. |
| Graphics | **VBoxVGA**, 32 MB, 3D **off** | PSP 7 is GDI; the legacy controller is where the 2000-era VESA modes come from. |
| Nested paging | **off** | Windows 2000 on AMD hosts is known to misbehave with nested paging; it stayed off for the whole validated run. |
| Firmware | BIOS | Windows 2000 cannot boot UEFI. |
| Audio / USB | off | Nothing to gain, one less driver to wedge setup. |
| Display | 1024x768, 16-bit, fixed | Comparable screenshots. Needs Guest Additions or a Super VGA driver; validate after install. |
| Network | NAT (PCnet Am79C973) | PSP needs no network. |
| Shared folder | `paintshop-ref` -> a staging dir on the host | Moves `.psp` files out without burning CDs. Needs Guest Additions: VirtualBox's guest table lists Windows 2000 as "works, with Additions" and the additions ISO ships an x86 installer for NT4+/2000+. **If the additions refuse to install**, fall back to the 1 GB VHD share disk (`vm-setup.ps1 -CreateShareDisk`): the guest formats it FAT32, the host attaches it with `Mount-DiskImage` while it is detached from the VM. |
| Snapshots | `clean-install`, `psp7-installed` | Re-arm after experimenting. |

QEMU equivalent (Route B), for reference:

```powershell
qemu-img create -f qcow2 D:\vm\psp7\win2000.qcow2 8G
qemu-system-x86_64 -accel tcg -M pc -cpu max -m 1024 -smp 2 `
  -drive file=D:\vm\psp7\win2000.qcow2,if=ide `
  -cdrom D:\vm\psp7\win2000pro.iso -boot d `
  -vga std -display gtk -net none
# after Windows is installed, reboot with the PSP ISO as -cdrom and -boot c
```

---

## 6. Capture protocol

Do this in **one pass per category**, saving PNGs into `docs/psp/reference/psp7-ui/`. Name files so
they sort: `menu-01-file.png`, `menu-01-file-open.png`, `dialog-file-new.png`, `palette-layers.png`.
Keep a running index in `docs/psp/reference/psp7-ui/INDEX.md` (this file *is* committed; it holds
our notes only, not the images).

### 6.0 How to take a screenshot (validated 2026-10-22)

Screenshots come from the **host**, straight off the guest framebuffer -- no in-guest screenshot
tool, no clipboard, no Guest Additions:

```powershell
& 'C:\Program Files\Oracle\VirtualBox\VBoxManage.exe' controlvm psp7-win2000 screenshotpng out.png
```

This works headless and in the GUI session, captures exactly the guest's pixels, and is scriptable:
open a menu with `keyboardputscancode`, then `screenshotpng`. Menus are therefore capturable by an
agent without touching the desktop. (Note: `keyboardputscancode` registers one scancode group per
invocation; sending `1c 9c` in a single call was silently ignored during the Windows 2000 install.)

### 6.1 Menu tree (the primary deliverable)

1. Maximise PSP, no document open.
2. Capture the **menu bar closed** (records top-level order and mnemonics).
3. For each top-level menu: open it, capture; then hover each item with a submenu and capture the
   flyout; descend one level per capture where submenus nest (Effects → Texture Effects → …).
4. Note for every item, in the transcription file:
   - label including ellipsis and `…`, accelerator underlines (e.g. `_O_pen…`);
   - default shortcut shown on the right, exactly as printed (`Ctrl+O`, `Shift+Ctrl+S`);
   - separator positions and grouping order;
   - checkbox (`Show Grid`) vs radio (`Fit to Window`) vs plain;
   - submenu nesting and the submenu's own separator structure;
   - disabled items in the default no-document state (a second pass with an open image records the
     enabled state);
   - items that only exist with a document open, and items that appear only in certain modes
     (e.g. 16-bit, layered).
5. Repeat the top-level pass **with a document open** and once more with a selection active: PSP
   greys items out differently, and that difference is our `enabled` predicate.

### 6.2 Tools and toolbars

- Default toolbar (the one PSP 7 ships with), each flyout expanded.
- **View → Toolbars → Customize**: the full tool-button inventory and the standard/public/Web
  toolbar sets.
- Tool Options palette for **every tool** (select each tool in turn), including the small palettes
  that replace it (Brush Variance, etc.).

### 6.3 Palettes and workspace

- Layers, Channels, Selections/Paths, Materials (foreground/background, styles), Colors (both the
  palette and the frame), History, Script Output, Overview.
- Dock/floating default layout; palette menu contents; each palette's Options dialog.
- View menu effects that change layout (Toolbars, Palettes, Full Screen Edit/Preview, Rulers,
  Grid/Guides).

### 6.4 Dialogs

Every dialog reachable from a menu, front and any tabs: New, Open, Save As (all format options),
Preferences (every tab), Image Size, Canvas Size, Resize, Rotate, Colour Depth, Crop, each
Adjust submenu dialog, Effects, Layers (new/adjustment/mask), Selections (modify/load/save), Print
preview, Batch Process, Scripting.

### 6.5 Window metrics (numbers we cannot get from screenshots alone)

Measure once and record in the transcription file: menu bar height, menu font and size, item
height, submenu arrow column width, palette title bar height, toolbar button size and spacing, icon
grid, default right-dock width, status bar height, the classic palette colours (capture as `#rrggbb`
samples, not as an image asset).

---

## 7. From captures to code

1. Transcribe into `docs/psp/menu-tree.psp7.md`, one table per top-level menu:
   `order | indent | label | shortcut | kind | submenu | enabled-when | notes`.
2. Generate `crates/ui-egui/src/psp_menu_catalog.rs` from that table (keep the table as the source
   of truth; the Rust file is generated and checked in). Every item is an engine command id (D7):
   where upstream's Photoshop command is semantically identical, reuse its id; otherwise create a
   `psp.*`/area-specific id and a stub that returns "unsupported" until implemented.
3. Use the enabled-state passes to write the `enabled` predicates and tests.
4. Use the dialogs to write the UI parity checklist; screenshots become the visual oracle for
   `cargo xtask psp-parity` (planned).

---

## 8. Corpus and other hostages of the same VM trip

**Status 2026-10-30:** the twelve images Jasc shipped with PSP 7.04 are already out, extracted
offline from the powered-off VDI with 7-Zip (`7z x "Windows XP-disk001.vdi" -r -ir!*.psp`), and
all parse. The matrix below still has to be generated in the guest. The method works without the
guest password; the VM only needs to be off, so power it down, read the VDI, power it back on.

Collect while the VM exists, so we do not have to go back:

- `.psp` files saved **by PSP 7** across the format's feature matrix: 8/16-bit, greyscale, palette,
  CMYK (v7 supports CMYK? record what the Save dialog offers), RLE vs raw, single layer vs many,
  layer masks, alpha channels, selections saved to channels, groups, vector/text layers, tubes.
  Record the exact PSP version and the options used in `corpus/README` (gitignored tree, notes
  committed).
- `.tub`, `.jbr`, `.pspbrush`, `.jsl`, `.pfr`, `.pal`, `.grd` samples, plus a couple of saved
  scripts (`.pspscript`).
- A handful of **deliberately corrupted** files (truncated, bad block length, absurd counts) for the
  error-path tests; mutation fuzzing can also start from the valid set.
- Screenshots of PSP's File → Save As format list and every format's options dialog, which is the
  writer scope for D11.

Permission note: files we generate in our own VM are ours to keep as fixtures (they contain no
third-party artwork). Files from the PsP community need written permission (next action 7).

---

## 9. Legal and clean-room rules

- The ISO is for personal interoperability testing; **never commit it, never redistribute it**.
- Screenshots stay in the gitignored reference tree. Only transcriptions (labels, menu order,
  geometry numbers) are committed.
- Do not copy PSP's 256-colour toolbar artwork, splash screens, icons, tubes or palettes into the
  application. Our icons are ours (or permissively licensed) — same layout, different art.
- Cite observed facts in our docs ("PSP 7's File menu has N items, in this order"), never paste
  manual prose (Corel/Jasc copyright).

---

## 10. Start checklist

- [x] Choose Route A (SVM + VirtualBox) or B (QEMU/TCG). -- **A**, 2026-10-21.
- [x] Obtain the Windows 2000 and PSP 7.04 images; record name/size/sha256 in `vm-images.md`.
      -- both fetched 2026-10-22, hashes verified against the items.
- [x] Install the hypervisor; confirm hardware accel (A) or accept TCG (B). -- VirtualBox 7.2.22,
      AMD-V confirmed 2026-10-22 (scratch VM booted).
- [ ] Install the guest: 1024x768, 16-bit, Classic theme. -- **Windows 2000 attempt abandoned
      2026-10-25** (GUI phase loops, section 12.1); the live guest is Windows XP, installed and
      running PSP 7.04.
- [x] Snapshot after install -- `psp7-installed` on the `Windows XP` VM (2026-10-25).
- [x] Install PSP 7.04; snapshot `psp7-installed`. -- 2026-10-25, Jasc Paint Shop Pro 7.04 from
      `PSP704_AE.iso`.
- [x] Capture pass 1: menu bar + every top-level menu, no document. -- 2026-10-25, plus every
      first-level flyout (better than planned); index in `docs/psp/psp7-ui-index.md`.
- [ ] Capture pass 2: same with a document open and with a selection. -- the with-document half is
      done; the selection pass is not.
- [ ] Capture pass 3: toolbars, tool options, palettes.
- [ ] Capture pass 4: dialogs.
- [ ] Transcribe `docs/psp/menu-tree.psp7.md`; generate the catalog.
- [ ] Save the corpus matrix into the VM shared folder and copy out.

---

## 11. Windows 2000 guest: the validated recipe and what went wrong on the way

Written 2026-10-22, after driving an install from the host. Everything below was observed on this
machine (VirtualBox 7.2.22, Ryzen 9 5900XT, Windows 11 Home) -- it is not folklore. `vm-setup.ps1`
already encodes it; this section explains why each value is there.

### 11.1 The working configuration

`ostype Windows2000`, BIOS firmware, 1024 MB, **1 CPU**, **IOAPIC on**, i440FX + PIIX4 IDE, 8 GB
dynamic VDI, **VBoxVGA** 32 MB with 3D off, nested paging off, NAT (PCnet), no audio, no USB.
Boot order `dvd, disk` for text mode, then `disk` only.

### 11.2 Three failure modes, in the order they appeared

1. **`STOP: c0000249` on the first GUI-phase boot.** That status is
   `STATUS_IMAGE_MP_UP_MISMATCH`: a uniprocessor kernel on a machine the loader considers
   multiprocessor. Setting **CPUs to 1** fixed it. With 2 CPUs the text-mode phase had installed
   the UP kernel anyway, so the two sides disagreed.
   How we identified it: `0xC0000249` in the Windows SDK's `ntstatus.h`
   (`C:\Program Files (x86)\Windows Kits\10\Include\<ver>\shared\ntstatus.h`).
2. **Hang at the "Starting Windows..." splash** after the above fix (screen painted, guest process
   at ~0% CPU). Not the display: it also hung with F8 -> *Enable VGA Mode*. The cause was the
   **IOAPIC**, which we had turned off while chasing (1). The ACPI HAL needs it. Turning the IOAPIC
   back on started the setup wizard immediately.
3. **Nested paging off** was tried between (1) and (2) and did not change either symptom; it stayed
   off because Windows 2000 on AMD hosts has documented trouble with it. Do not credit it with a fix.

### 11.3 Host-side techniques that made this possible

- **Screenshots** without Guest Additions: `VBoxManage controlvm <vm> screenshotpng <file>`.
  Section 6.0. This is also how the capture passes will work: keyboard input + screenshot, fully
  scriptable.
- **Reading the guest's disk from the host without admin**: 7-Zip opens the VDI and walks the NTFS
  inside it -- `& 'C:\Program Files\7-Zip\7z.exe' l <disk>.vdi` and
  `7z x <disk>.vdi -so 'boot.ini'` (used to read `boot.ini`, `WINDOWS\repair\setup.log`).
  `Mount-DiskImage` on a VHD **fails in a non-elevated shell** ("A required privilege is not held by
  the client"), so the 7-Zip route is the one to reach for.
- **Keyboard automation**: `controlvm keyboardputscancode` registers **one scancode group per
  invocation**. Sending `1c 9c` (Enter make+break) in a single call was silently ignored; sending
  `1c`, then `9c`, worked. Extended keys are two bytes in one call (`e0 50` = Down).
- **NTLDR's F8 menu** is reachable by spamming F8 for ~6 s after the CD prompt. Count the Down
  presses carefully and **screenshot before pressing Enter**: from *Safe Mode*, "Enable Boot
  Logging" is **3** downs, not 4 (4 lands on *Enable VGA Mode*).
- `boot.ini` for this install is `multi(0)disk(0)rdisk(0)partition(1)\WINDOWS` and the system root is
  `C:\WINDOWS` (not `WINNT`, as a 9x-era habit suggests).

### 11.4 Resume point (2026-10-22, late)

The VM `psp7-win2000` exists on `D:\vm\psp7-win2000\` (VDI ~1.3 GB) and is **powered off**
deliberately, mid-install: text-mode setup completed, file copy completed, and the GUI wizard had
reached "Installing Devices" (~50%). Nothing is corrupted by this -- the wizard restarts at the same
step on the next boot.

1. `docs\psp\vm-setup.ps1 -BootFromDisk` (disk-only boot, so no stray keypress re-enters setup).
2. `VBoxManage startvm psp7-win2000` -- finish the wizard: regional settings, name/org, product key
   (the item description in `vm-images.md` records where the key lives), computer name, admin
   password, date/time, network (Typical), workgroup, finish, reboot, log in.
3. Set the display to 1024x768 / 16-bit (Guest Additions, or a Super VGA/VBEMP driver if the
   additions refuse) and the Windows Classic theme; then snapshot `clean-install`.
4. Mount the PSP ISO (`vm-setup.ps1 -AttachPspIso`), install PSP 7.04, snapshot `psp7-installed`.

---

## 12. The Windows XP reference guest (taken 2026-10-25)

**Status: this is the live path.** `Windows XP` (VirtualBox, Spanish XP UI) has Jasc Paint Shop Pro
7.04 installed, a snapshot `psp7-installed`, and the first capture pass done
(`docs/psp/reference/psp7-ui/`, index committed at `docs/psp/psp7-ui-index.md`; transcription at
`docs/psp/menu-tree.psp7.md`).

### 12.1 Why XP replaced the Windows 2000 plan

The Windows 2000 guest (sections 5, 11) installs but its GUI phase never completes: after
"Installing Components" it returns to "Installing Devices" and then "Regional Settings" instead of
"The Completing the Windows 2000 Setup Wizard", indefinitely. The disk is not broken --
`boot.ini` has already been rewritten to the finished single-entry form, ~5,300 files are in place,
and `C:\WINDOWS\setuperr.log` contains only benign catalog-signature noise (old certificates vs the
modern clock). Text mode, file copy and the first GUI pass all succeed; setup simply never marks
itself done and re-arms. Chasing it is a Windows 2000 setup archaeology project with no bearing on
Paint Shop Pro, so an XP guest replaced it.

XP is a legitimate target: PSP 7.04 shipped for it (95/98/ME/NT4/2000/XP), and the Win32 common
controls it renders with are the same classic GDI chrome that matters for our look-alike.

### 12.2 The guest as it stands

| Item | Value |
|---|---|
| VM | `Windows XP` (UUID `4e55a548-e58c-46f8-8347-a03c0adec199`), 1689 MB RAM, 1 CPU, VBoxVGA, nested paging on |
| Disk | `C:\Users\gabri\VirtualBox VMs\Windows XP\Windows XP-disk001.vdi` (10 GB), single C: partition |
| CD | the PSP ISO is attached at IDE 1:0 while the machine runs (the XP install ISO was ejected) |
| Guest | Windows XP Professional SP3, Spanish UI, 1024x768 desktop; **Guest Additions 6.1.10** installed (VBoxService, VBoxSF and VBoxVideo all report in `guestproperty enumerate`) |
| Snapshot | `psp7-installed` -- PSP 7.04 installed, tip of the day dismissed, one 300x300 RGB document open |
| PSP | **Jasc Paint Shop Pro 7.04** (`Help > About`: "Version 7.04", (c)1991-2001 Jasc Software) |
| Software | installed from `PSP\setup.exe` on `PSP704_AE.iso` (the MSI inside `PSP\`), default components |

Drive letters: `C:` is the disk, `D:` is the PSP CD-ROM.

### 12.3 Driving it from the host

Guest Additions are installed, so `VBoxManage guestcontrol` and shared folders are available in
principle -- but `guestcontrol run/copyto` still needs the guest account's credentials, which we do
not have yet, so **every capture so far was taken the sober way**: no in-guest agent, just
`screenshotpng` plus injected scancodes. Two committed helpers do the work:

```powershell
# type text / press keys / open a menu, then screenshot
docs\psp\vm-tools\vm-keys.ps1 -VmName "Windows XP" -Keys "ctrl+n"
docs\psp\vm-tools\vm-keys.ps1 -VmName "Windows XP" -Keys "f10,right,right,right,right,down,down,right" -Shot out.png
docs\psp\vm-tools\vm-keys.ps1 -VmName "Windows XP" -Text "D:\PSP\setup.exe"

# open one menu flyout, verify the screenshot really shows it, retry if not
docs\psp\vm-tools\capture-flyout.ps1 -MenuIndex 5 -ItemIndex 2 -Shot menu-05-effects-blur.png
```

What the first pass taught:

- **`keyboardputstring` is fine for dialog text but not for masked fields** (product keys): it types
  faster than the control accepts and characters land in the wrong box. `vm-keys.ps1 -Text` types
  one scancode group at a time with a delay and got the key in correctly.
- **Scancode bytes are separate argv entries**: `keyboardputscancode 2a 18` works, `"2a18"` and
  `"2a 18"` are both rejected ("is not a hex byte"). Extended keys are two bytes in one call
  (`e0 50` = Down).
- **Mnemonics are not reliable**: PSP 7 does not draw its menu underlines in this guest, so
  `Alt+<letter>` is a guess. `F10` activates the menu bar, then `Right`/`Down` navigate
  deterministically. Do that instead.
- **Keystrokes get dropped** when a long sequence runs fast. Every menu capture is therefore
  verified by decoding the PNG and measuring the white fraction of the flyout region; failures are
  retried with slower timing (this is what `capture-flyout.ps1` does). A short flyout has a small
  white fraction, so the threshold is per-capture, not absolute.
- **The guest keyboard layout is Spanish, so scancodes do not type US characters.** A raw scancode or
  a `keyboardputstring` backslash becomes another glyph, and a save dialog silently accepted
  `C:\corpus'rgb-300` instead of `C:\corpus\rgb-300`. Type file names without punctuation (plain
  letters and digits, into My Documents) and move files out by other means; do not try to fight the
  layout. (The file with the stray quote was not present in the disk image on 2026-10-30; the
  shipped samples were, and those are what the corpus uses for now.)
- The guest account is called **`Windows XP VBOX`** (seen at the cmd prompt). `guestcontrol` still
  fails for every password we tried, so use `screenshotpng` + scancodes, or power the VM off and read
  files out of the VDI with 7-Zip.
- **The Tip of the Day dialog does not take keyboard focus** while the main window does: Space,
  Enter and Escape do nothing to it. Opening the File menu (Alt+F, or F10 then Down) dismisses it.
  That is also how `Show tips on startup` was left unchecked in the snapshot state.

### 12.4 What is captured and what is next

Captured: menu bar with and without a document (all twelve menus appear only once a document
exists), every top-level menu, every first-level flyout, the New Image and About dialogs, and a
second pass with everything selected (PSP greys items differently: Image > Crop To Selection is
enabled only with a selection). All of it is transcribed in `docs/psp/menu-tree.psp7.md`; the capture
index and pass definitions are in `docs/psp/psp7-ui-index.md`.

Corpus: one file has been saved *by PSP 7 in the guest* as `rgbtest` (300x300, 16.7M colours,
transparent, one layer) in the guest's My Documents. It has not been extracted yet -- the cleanest
routes are a shared folder (needs the VM powered off to add it) or reading the VDI with 7-Zip after
a shutdown; `guestcontrol` needs the account password, which we do not have.

Next (in order): tool options per tool; palettes and their menus; the dialogs listed in section 6.4;
window metrics from these captures; and the wider `.psp`/`.tub`/`.jbr` corpus (section 8), including
saving the same document in each colour depth and each compression so the reader can be checked
against real files. The ordering for the next session is kept in `HANDOVER.md` section 4.
