# PSP 7 reference VM: plan and capture protocol

Goal: get an **authoritative** PSP 7.04 running on this machine, so the menu tree, dialogs, tool
bars, palettes and file formats are observed rather than guessed. Everything we write stays
clean-room (D-rules in `docs/psp/VISION.md`): we copy *labels, layout and behaviour*, never
artwork, icons, palettes as assets, or code.

Status 2026-10-22: **host ready, guest not installed.** SVM is on and VirtualBox 7.2.22 boots VMs
with hardware acceleration (verified with a throwaway headless VM). The remaining gate is the
Windows 2000 / PSP 7.04 install media -- see `docs/psp/vm-images.md`.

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
| CPUs | 2 | Faster installs; PSP itself is single-threaded. |
| Disk | 8 GB VDI, dynamically allocated, on D: | Room for PSP + samples. |
| Graphics | VBoxSVGA, 64 MB, 3D **off** | PSP 7 is GDI; no GL needed. |
| Display | 1024×768, 16-bit, fixed | Comparable screenshots. |
| Network | NAT (or none) | PSP needs no network. |
| Shared folder | `paintshop-ref` → a staging dir on the host | Moves `.psp` files out without burning CDs. |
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
- [ ] Obtain the Windows 2000 and PSP 7.04 images; record name/size/sha256 in `vm-images.md`.
- [x] Install the hypervisor; confirm hardware accel (A) or accept TCG (B). -- VirtualBox 7.2.22,
      AMD-V confirmed 2026-10-22 (scratch VM booted).
- [ ] Install the guest: 1024×768, 16-bit, Classic theme.
- [ ] Snapshot `clean-install`.
- [ ] Install PSP 7.04; snapshot `psp7-installed`.
- [ ] Capture pass 1: menu bar + every top-level menu, no document.
- [ ] Capture pass 2: same with a document open and with a selection.
- [ ] Capture pass 3: toolbars, tool options, palettes.
- [ ] Capture pass 4: dialogs.
- [ ] Transcribe `docs/psp/menu-tree.psp7.md`; generate the catalog.
- [ ] Save the corpus matrix into the VM shared folder and copy out.
