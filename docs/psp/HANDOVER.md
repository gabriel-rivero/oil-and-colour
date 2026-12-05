# Handover

Last updated: **2026-12-05** (`.psp` pixel decoding landed and the app opens PSP files with their
layers; dependencies updated). Next session starts at section 4.
Read this first, then `docs/psp/VISION.md`, then `docs/psp/roadmap.md` section "Immediate backlog".

## 1. Where the work stands

Phase: **end of investigation, first code in the tree, reference app captured.** The reference
application runs in a VM we can drive from the host, its menu tree is written down, and the first
crate parses the container format.

Decided (see `docs/psp/decisions.md`):

- Fork **PhotoCraft** (Apache-2.0) rather than build from scratch (D1).
- Behaviour spec is **PSP 7.04**, PSP 9 manual as tie-breaker (D2).
- Our licence: **Apache-2.0** (D3).
- Base pinned at **`38bc5e91`** (2026-10-21) (D4).
- Public name **Oil & Colour** (slug `oil-and-colour`); internal `paintshop-rs` (D6).
- Every menu item is an **engine command** (D7).
- **Browser + Workspaces before effects** (D8).
- Read PSP formats broadly, write PSP 7-compatible narrowly (D11).
- **Reference guest is Windows XP, not Windows 2000** (D14, 2026-10-25); PSP 7.04 is installed
  there and snapshot `psp7-installed` exists.
- **No scheduled CI; platform jobs are manual** (D15, 2026-10-30), after the nightlies failed daily
  and exhausted the private repo's Actions minutes.

Done on 2026-12-05 (all committed):

- **`.psp` pixels decode.** `crates/psp-format` now decompresses RLE, PNG-style LZ77 and JPEG
  composites and decodes the composite image plus every raster layer's colour, transparency
  (folded into alpha) and user mask, at 1/4/8/24-bit, with palette expansion, plus the stored
  selection and alpha channels. All twelve corpus files decode; decoded composites match PSP's own
  rendering by eye.
- **File > Open reads `.psp`.** `crates/io/src/psp.rs` builds a document with each raster layer's
  name, rectangle, opacity, blend mode, visibility and mask, the file's alpha channels and its
  selection; vector/adjustment/group layers are skipped with a warning; a file with no raster layer
  opens from its composite. The open dialog lists "Paint Shop Pro", and Save As defaults to
  `.pcraft` (PSP export is M3).
- Verified end to end: all twelve corpus files open through `photocraft-cli info/convert`;
  `Collage.psp` brings in 8 layers with correct placement, opacities and blend modes. In the running
  app (release build, control channel) `Collage.psp` shows its layers in the Layers panel and
  `Guitar.psp` opens from its composite; screenshots in `baseline/psp-collage.png` and
  `baseline/psp-guitar.png`. A Paint Shop Pro image named `.psp` is no longer mistaken for
  Photoshop's `Keyboard Shortcuts.psp` XML.
- **The PSP menu catalog.** `crates/ui-egui/src/psp_menu_catalog.rs` holds all 185 transcribed  rows (12 menus: labels, shortcuts, kinds, separators, greyed state), mapping items whose command
  exists to engine ids and the rest to `psp.` stubs; a unit test re-parses
  `docs/psp/menu-tree.psp7.md` and fails on any drift. The menus are not swapped into the shell
  yet.
- Dependencies updated (`cargo update`), workspace `cargo check --all-targets` green, and the
  workspace clippy run made clean under Rust 1.100 (`-D warnings`; five pre-existing lints fixed
  in `cms`, `raw`, `algo`, `engine`).

Done on 2026-10-25 (all committed):

- `crates/psp-format` -- standalone L0 crate: signature, file header (format versions 3-7), the
  `~BK` block walker, typed prefixes for image attributes / composite / JPEG / layer info.
  48 tests (15 unit, 30 synthetic, 1 corpus over 12 real files, 2 doctests); `clippy -D warnings`,
  `cargo xtask layers` and the wasm check pass. No pixel decoding.
- **Real PSP 7 corpus** (2026-10-30): the twelve sample images shipped with PSP 7.04, extracted from
  the guest's VDI offline with 7-Zip (no password, no boot). All parse as format 5.0, LZ77, 1-17
  layers; the first time the parser met files PSP actually wrote. In `corpus/psp7/` (gitignored).
- Jasc Paint Shop Pro 7.04 installed in a Windows XP VirtualBox guest, driven entirely from the
  host; snapshot `psp7-installed`; capture index at `docs/psp/psp7-ui-index.md`.
- **`docs/psp/menu-tree.psp7.md`: the observed menu tree.** 12 menus, 153 items, 32 separators,
  every first-level flyout inlined, plus a selection-active pass. Enabled states were measured by
  pixel colour. Gaps are declared in the file (File > Import flyouts, Export > Plug-in Export,
  Objects > Distribute/Make Same Size, Effects > Plug-in Filters).
- Host-side capture tooling committed in `docs/psp/vm-tools/` (`vm-keys.ps1`, `capture-flyout.ps1`),
  with the lessons that made it work in `vm-plan.md` section 12.3.
- ~~Two `.psp` files saved by PSP itself in the guest~~ **Superseded 2026-10-30:** the guest image
  contained the twelve shipped PSP 7.04 samples, which are now extracted and parsing; the two
  generated files (`rgbtest`, `rgb-300`) were not in the image and still need regenerating.

## 2. Machine state

### Desktop (this machine, Windows, `DESKTOP\gabri`, tailnet `100.94.212.71`)

Project directory: `C:\Users\gabri\projects\paintshop-rs\`

| Item | State |
|---|---|
| Rust | rustup **1.99.1** (msvc), `%USERPROFILE%\.cargo` -- installed 2026-10-21 |
| C++ linker | **VS 2022 Build Tools** 17.14.42, VCTools / MSVC 14.44.35207 -- installed 2026-10-21 |
| PhotoCraft base | **The repo is now the fork**: `Cargo.toml`, `crates/`, `apps/` at the root @ `38bc5e916c4d0d8536d8d81f2a4d3f2950b4c749`; `vendor/` clone deleted 2026-10-21 |
| Reference PDFs | `docs/psp/reference/` (3 specs + 2 manuals), gitignored |
| Build status | **Unblocked and verified 2026-10-21 evening (after reboot)** -- see below |
| GPU | NVIDIA RTX 4060 Ti, DX12 (wgpu), 7949 MB video memory, ~93 fps idle |
| Virtualization | **SVM on**, VBS off. VirtualBox 7.2.22 runs accelerated guests (verified 2026-10-22). **The live reference VM is `Windows XP`** (PSP 7.04 installed, snapshot `psp7-installed`, 2026-10-25); the Windows 2000 VM `psp7-win2000` is a dead end kept for reference (`vm-plan.md` 12.1) |
| VM install media | `docs/psp/reference/vm/Win2kProSP4en-US.iso` + `PSP704_AE.iso`, fetched from archive.org 2026-10-22, hashes verified against the items (`docs/psp/vm-images.md`) |

**The blocker (resolved):** Smart App Control was **on** (`VerifiedAndReputablePolicyState = 1`).
Every locally compiled binary was refused with `An Application Control policy has blocked this file.
(os error 4551)`; CodeIntegrity log 3033/3077 named `build-script-build.exe`. No exclusions exist.
It was also blocking ComfyUI's embedded Python. Registry set to `0` with elevation on 2026-10-21;
**a reboot is required before it stops enforcing**. This is one-way: SAC cannot be re-enabled
without resetting Windows. Details: `docs/psp/dependencies.md`, section "Windows desktop".

**After the reboot (verified):** `VerifiedAndReputablePolicyState = 0`. Then, on 2026-10-21 evening:

```powershell
cd C:\Users\gabri\projects\paintshop-rs          # the fork root, not a vendor clone
$env:PATH="$env:USERPROFILE\.cargo\bin;$env:PATH"
cargo check --workspace --all-targets     # PASS, 3m 05s, no errors
cargo build --release -p photocraft       # PASS, 10m 43s, exit 0
```

The GUI launched, the canvas works, and two baseline screenshots are committed in `baseline/`
(`step0-default.png` welcome screen, `step0-canvas-stroke.png` a 1200x800 RGB doc with a painted
stroke). Boot notes worth keeping:

- **Never launch the app with a shell that closes its stderr.** It panics with
  `failed printing to stderr: The pipe is being closed. (os error 232)` and the crash guard logs it
  as an internal error. Use `Start-Process -RedirectStandardOutput/-RedirectStandardError`.
- GPU picks **dx12**, not Vulkan: `gpuInfo.fallback` says "the previous start didn't finish on
  vulkan (NVIDIA GeForce RTX 4060 Ti); using dx12". Harmless, but it is why the backend is DX12.
- Drive it with `--control 7878 --control-token-file <file> --automation-read-root <dir>
  --automation-write-root <dir>`. `ui.screenshot {"path":"baseline/x.png"}` writes relative to the
  write root; `paint.stroke` and `engine.execute` work headlessly through the same channel.

**Second reboot (UEFI SVM, 2026-10-22):** `systeminfo` now reports `Virtualization Enabled In
Firmware: Yes`; VBS is still off, so nothing contends for AMD-V. `VBoxManage list hostinfo` reports
`Processor supports HW virtualization: yes` (plus nested paging and unrestricted guest). A throwaway
headless VM booted and powered off cleanly, so the hypervisor really initialises.

**Same night, the VM went in:** media fetched and hash-verified, `docs/psp/vm-setup.ps1` written, and
`psp7-win2000` created and driven through Windows 2000 text-mode setup from the host (scancodes +
`controlvm screenshotpng`). The GUI wizard reached "Installing Devices" and was powered off there so
the machine could be shut down; nothing is half-written. Two settings decide whether this guest boots
at all -- **1 CPU** and **IOAPIC on** -- and section 11 of `docs/psp/vm-plan.md` explains both, plus
the resume procedure (11.4).

### Server (`gabriel-server`, Intel N250, 4c/16 GB, no dGPU)

`ssh grivero@gabriel-server` (tailnet `100.76.61.107`; Tailscale must be up -- it was stuck
"starting" on the desktop at one point, `tailscale up` fixed it).

- Project copy: `~/projects/paintshop-rs/` (README, docs, spec PDFs, `vendor/photocraft` source only)
- **Verified there on 2026-10-21:** `cargo check --workspace --all-targets` PASS, zero errors,
  ~6m50s; `cargo build --release -p photocraft-engine -p photocraft-psd` PASS, ~6m.
- Toolchain was **removed** after verification (rustup uninstalled, apt rustc/cargo removed,
  `target/` deleted) to hand the desktop clean. Do not assume cargo exists there.
- No GPU: GUI only via llvmpipe/Vulkan, slow. Real UI work belongs on the desktop.

### GitHub

Private repo: <https://github.com/gabriel-rivero/oil-and-colour> (created 2026-10-21, branch `main`).
First push: `619631b` -- docs only, 12 files. `vendor/` and the reference PDFs are gitignored;
they get re-cloned or re-rooted per D5. Auth comes from the stored `git` credential for
`gabriel-rivero` (token scopes: `repo`, `workflow`).

### Obsidian

`ObsidianMainVault/Projects/Paintshop-RS.md` is the index note; it points here and records the
handover chain (server -> desktop).

## 3. What is verified vs assumed

Verified:

- Upstream builds and passes `cargo check` on Windows too (`--workspace --all-targets`, 3m 05s,
  2026-10-21 evening, after the SAC reboot).
- Upstream's release build of the desktop app succeeds on Windows (10m 43s), the window opens and
  the canvas renders and paints (baseline screenshots in `baseline/`).
- wgpu/DX12 runs on this desktop's RTX 4060 Ti at ~93 fps idle.
- Upstream builds and passes `cargo check` on Linux.
- Upstream's release build of engine + psd succeeds.
- Upstream's full `cargo test --workspace` on Windows: 4,798 passed, 2 failed, 54 ignored; both
  failures are upstream GPU-timing tests, not our bug (next action 3a/3b).
- Our desktop toolchain is complete: Smart App Control off and AMD-V (SVM) enabled, VirtualBox
  7.2.22 booting guests with hardware acceleration (2026-10-22).
- Windows 2000 Professional SP4 installs in VirtualBox on this host once the guest is given 1 CPU
  and the IOAPIC (2026-10-22): text mode and the file copy complete, but its **GUI phase loops
  forever** after "Installing Components" -- see 2026-10-25 below.
- **Jasc Paint Shop Pro 7.04 runs in a Windows XP VirtualBox guest** (2026-10-25): installed from
  `PSP704_AE.iso`, `Help > About` reports "Version 7.04", and the app can be driven from the host
  with nothing but `VBoxManage` (screenshots + scancodes). Every top-level menu and every
  first-level flyout has been captured.
- The XP guest's registry, installed tree and PSP palette layout all look normal; no driver work
  was needed. The guest is **Windows XP Professional SP3 (Spanish UI) with Guest Additions 6.1.10**
  (`guestproperty enumerate` reports VBoxService, VBoxSF and VBoxVideo); `guestcontrol` still needs
  the account credentials, which we do not have, so all driving is scancodes + screenshots.
- `crates/psp-format` parses the container: 48 tests green (including a 12-file real corpus),
  `cargo xtask layers` accepts it as
  standalone L0, clippy `-D warnings` clean, `wasm32-unknown-unknown` checks.
- **The PSP 7 menu tree is now an observed fact**, not a guess: twelve menus, one of which (Help)
  has no submenu, plus ~30 flyouts, captured at 952x727 from the running application.
- The PSP format has public specs v3-v8; v5, v6, v7, v8 PDFs are on disk.
- No Rust crate exists for the PSP image format (crates.io, 2026-10-21).
- PSP 2023 is the last release, Windows-only, dormant per Corel support (Mar 2025).

Assumed / not yet verified:

- That our planned `.psp` writer output opens in real PSP 7. (Now *testable*: the guest can save a
  file from PSP and we can compare, and a file we write can be opened there.)
- Any performance number on this hardware.
- Whether PSP 7 saves in streamed/compressed forms our planned writer must reproduce for
  byte-compatibility (the guest can answer this).
- How PSP enables items under *partial* selections and exotic modes (16-bit, greyscale, palette):
  captured for "no document", "document" and "everything selected" only.

## 4. Next actions, in order

**Next, in this order (2026-12-05).** (History below is kept for the record.)

0. **Done 2026-12-05:** `.psp` composites and raster layers decode and open in the app;
   dependencies updated. The work remaining for M2's exit: generate the corpus matrix (item 2) and
   use it to test masks, palette files and 16-bit files; decode vector/adjustment layers or keep
   the warning; then M3 (the writer). The menu catalog (item 5) is the next M1 step.

1. ~~**Unblock the corpus.**~~ **Done 2026-10-30, offline.** The guest was powered off and its
   `Windows XP-disk001.vdi` read directly with 7-Zip
   (`7z x "<vdi>" -r -ir!*.psp`), so no guest password was needed. That yielded the **twelve
   PSP 7.04 sample images** installed with the application: Collage, Electric Corn, Globe, Guitar,
   Jazz Man, Landscape with Tree, Logo, Music Logo, Vectors, World Map, the imagemap template and
   the slice template. `crates/psp-format` parses all twelve: `tests/corpus.rs` asserts format 5.0,
   attributes first, a layer bank present and a sane active layer, and skips cleanly when the
   gitignored corpus is absent. All are LZ77, 24 bpp, 1-17 layers, and several carry table/alpha
   banks, so they exercise more than the container.
   The two files generated in the guest (`rgbtest.psp`, `rgb-300.psp`) were **not** in the image;
   regenerate the matrix (step 2) if they are still wanted.
   Next: decode the composite and the layer bank against these files -- the container is no longer
   the unknown. **Done 2026-12-05:** both decode; see section 1.
2. **Generate the corpus matrix** in the guest while it is open: the same small document saved as
   16-bit, greyscale, 256/16-colour palette, with 2+ layers, a layer mask, an alpha channel, a saved
   selection, text, and a picture tube. Name them plainly (letters/digits only -- the guest keyboard
   is Spanish and punctuation becomes the wrong glyph), then extract as in step 1.
3. **Capture pass 3 and 4** on the same VM: Tool Options for every tool, the palette menus
   (Layers/Channels/History/Overview...), and the dialogs (`File > Preferences` has eight entries;
   then Image Size, Resize, Canvas Size, colour depth, Adjust/*, a few Effects dialogs).
4. **Window metrics**: measure menu font/height, palette title bars, toolbar buttons, palette
   widths from the existing captures (pixel measurement, not new screenshots) and append a
   "Metrics" section to `docs/psp/menu-tree.psp7.md`.
5. **Generate `crates/ui-egui/src/psp_menu_catalog.rs`** from the transcribed tree: exact ids for
   items that map to an upstream command, `psp.*` stubs returning "unsupported" for the rest, and a
   test that the file and `menu-tree.psp7.md` agree (same order, same labels).
6. Then the roadmap's M1 work proper: replace Photoshop's menus with PSP's, remap shortcuts, theme.

<details>
<summary>History: the 2026-10-21/22 actions (all done or superseded)</summary>

1. ~~**Reboot.**~~ **Done 2026-10-21 evening.** `cargo check --workspace --all-targets` passed clean
   in 3m 05s and `cargo build --release -p photocraft` in 10m 43s.
2. ~~`cargo run --release -p photocraft` ... visual baseline~~ **Done.** Window opens, canvas
   paints, baselines in `baseline/`. Two artefacts: launch detached (a closed stderr pipe makes it
   panic) and note the dx12 fallback in `gpuInfo`.
3. ~~`cargo test --workspace` -- record pass/fail and wall time~~ **Done 2026-10-21, with one
   environment-specific failure.** 167 test binaries, **4,798 passed, 2 failed, 54 ignored**; test
   build 9m 09s, execution ~3 min, total wall ~12 min. The 2 failures are in
   `crates/gpu/tests/timing.rs` and they are **not our bug** (see next actions 3a).
   3a. **Open upstream issue (optional but cheap):** `a_refresh_that_submits_several_times_is_one_measurement`
      fails on this desktop because it assumes `wall - submit` is GPU time. With a 24 MB budget the
      refresh evicts as it goes and submits 2 command buffers; measured here: `submit 18.3 ms`,
      `waited wall 23.2 ms`, `summed gpu 1.5 ms`. The 4.9 ms gap is eviction/readback overhead that
      is never GPU-timed, so the assertion `t.ms >= (wall - submit) * 0.6` (needs 2.94 ms) fails.
      The sibling test `gpu_time_tracks_execution_not_submission` guards exactly this with an early
      `wall < 3 * submit` skip; the batched test has no such guard. Fails deterministically on this
      machine (3/3 runs), passes on slower GPUs where execution dominates.
   3b. The second failure, `gpu_time_tracks_execution_not_submission`, is genuinely flaky (failed in
      the workspace run, passed on every isolated re-run). Worth a note, not a blocker.
4. ~~Re-root the repo as a fork (D5)~~ **Done 2026-10-21 evening.** PhotoCraft 38bc5e91 now lives
   at the repo root; our docs moved to `docs/psp/`; `upstream` remote added; the `vendor/` clone
   and its 63 GB `target/` were removed (the build cache was moved to `./target` first). The root
   `README.md` is ours; upstream's is frozen at `docs/psp/upstream-readme.md`. `.gitignore` is
   upstream's rules plus a marked "our additions" block. Verifying the new root needed a **full
   `cargo clean`**: moving `target/` carried build scripts that still pointed at the deleted clone
   (see gotchas).
5. Extract the PSP 9 menu tree from `docs/psp/reference/psp9-user-guide.pdf` -- **partly done, and
   the PDF is not the right source.** Text extraction works (a throwaway `pdf-extract` binary
   outside the repo; `python` is still the Store stub, `pdftotext` still absent): 901,698 bytes,
   19,534 lines. But the guide documents *features*, not menus: no menu-reference chapter, no
   shortcut appendix. Only inline `Menu > Item` mentions exist, which yield **206 candidate paths
   across 11 menus**, no submenus, order or state rules. They are saved, clearly labelled as
   non-authoritative, in `docs/psp/psp9-menu-paths.md`.
   5a. **The authoritative tree needs a running PSP 7.** Plan, host findings and the full capture
      protocol are in `docs/psp/vm-plan.md`. Blocker found 2026-10-21 and **cleared 2026-10-22**:
      AMD-V (SVM) was off in firmware and is now on (see 5b). Windows 11 Home has no Hyper-V, so
      Route B (QEMU/TCG) stays the fallback only. The same trips also produce the `.psp` corpus,
      dialog screenshots and window metrics; do not start drafting `psp_menu_catalog.rs` from the
      PDF seed.
   5b. **Resume point (2026-10-22, after the SVM reboot).** VirtualBox 7.2.22 is installed and
      verified accelerated:
      1. ~~Confirm acceleration.~~ **Done 2026-10-22.** `Virtualization Enabled In Firmware: Yes`;
         `VBoxManage list hostinfo` -> `Processor supports HW virtualization: yes`; a throwaway
         headless VM started and powered off, so AMD-V is live. VBS stays off (no contention).
      2. ~~Install media.~~ **Done 2026-10-22.** Both ISOs fetched from archive.org into
         `docs/psp/reference/vm/` and hash-verified; manifest in `docs/psp/vm-images.md` (committed,
         because that tree is gitignored).
      3. ~~Create the VM.~~ **Done 2026-10-22.** `docs/psp/vm-setup.ps1` creates it idempotently;
         `psp7-win2000` is on `D:\vm\` and got through Windows 2000 text mode plus the file copy.
         **The GUI wizard is unfinished** -- resume at `docs/psp/vm-plan.md` section 11.4, then
         snapshot `clean-install`, install PSP 7.04, snapshot `psp7-installed`.
   5c. ~~Then capture pass 1 (menu bar and every top-level menu)~~ **Done 2026-10-25** -- on the
      Windows XP guest, and more than planned: all twelve menus, every first-level flyout, New Image
      and About. See `docs/psp/vm-plan.md` section 12 and `docs/psp/psp7-ui-index.md`.
6. ~~Create `crates/psp-format` skeleton~~ **Done 2026-10-25.** Signature, header (format 3-7),
   the `~BK` walker, typed block prefixes; 47 tests at the time (48 with the corpus test);
   registered as a standalone L0 crate.
7. **Transcribe the captured menus** into `docs/psp/menu-tree.psp7.md` (the file
   `psp_menu_catalog.rs` will be generated from), then do the remaining capture passes on the same
   VM: selection active, tool options, palettes, dialogs, window metrics.
8. **Save the corpus from the guest**: open some photographs, build documents with layers, masks,
   alpha channels, text, tubes, save as `.psp` (and `.tub`, `.jbr`, `.pal`), and copy them out with
   a share disk or by attaching the VDI offline. Files made in our own VM are ours to keep; ask the
   community only for files from other machines (with written permission).
9. Set up CI on the fork (check, layers, tests, wasm, snapshot) once a remote exists.

</details>

## 4a. CI state (2026-10-30)

- **Nightly schedules removed** (`62ca872`): FreeBSD, Perf (nightly) and Windows ARM64 were
  inherited from PhotoCraft and every scheduled run failed on this fork -- the FreeBSD VM never
  passed, perf has no baseline for this branch, and the ARM64 MSI never reached the ARM64 runner.
  All three remain available via `workflow_dispatch` (and their packaging-path PR triggers).
- **README tool-list test fixed.** The fork's README rewrite dropped the `<h4>... tools</h4>` block
  that `crates/ui-egui/src/state.rs::readme_tool_list_matches_tool_all` parses, which failed the
  Windows unit leg on every run. The block is back under `## Tools`, labelled as the inherited
  Photoshop set that M1 replaces. Verified locally: `cargo test -p photocraft-ui-egui --lib
  readme_tool_list_matches_tool_all` passes.
- **Executable bits restored.** Re-rooting the fork from Windows dropped the exec bit on all 15
  tracked `*.sh` files, so the web build died with `packaging/web/package.sh: Permission denied`
  (exit 126). They are `100755` again; `git ls-files -s '*.sh'` should never show `100644`.
- **Linux disk headroom.** The first main run failed at link with `ld terminated with signal 7
  [Bus error]` and `Free space left: 66 MB`. The background toolchain delete is now a synchronous
  `Free disk space (Linux)` step that also drops the swap file and prunes Docker images, and
  prints `df -h /` before and after. Watch the next run: if it is still tight, the next lever is
  `CARGO_PROFILE_DEV_DEBUG: 0` on the Linux test legs.
- Dependabot is still opening daily cargo/actions update PRs; their CI runs will stay red until
  this push lands. Consider pausing it (`dependabot.yml`) while the fork is being reshaped.
- **Actions minutes are exhausted (2026-10-30/31).** Every job on the `b838ac3` push was created
  and then failed in 2 seconds with zero steps -- across all five workflows at the same instant.
  That is the private-repo minute quota / spending limit, not a workflow bug: the schedules we
  removed had burned hours a day (FreeBSD alone is "one to several hours" per run) on top of
  25-30 minute CI runs for every dependabot PR. Options: wait for the monthly reset, set a
  spending limit, or make the repository public (public repos get free standard runners) once the
  history is ready to be seen.
- **Inherited workflows disabled** (reversible, files kept): SonarCloud (needs a token we do not
  have), Nix (not a target), Documentation (mdBook), Packaging lint. Active: CI, Release, FreeBSD,
  Perf (manual), Windows ARM64 -- the last three are `workflow_dispatch`-only now.

## 5. Gotchas learned the hard way

- **A VirtualBox disk can point at a deleted medium and still look like a VM.** `psp7-win2000`
  would not start ("Could not open the medium ... diag.vhd"): IDE port 0 referenced a diagnostic VHD
  that had been deleted, not the guest disk. Fix: `VBoxManage storageattach <vm> --storagectl IDE
  --port 0 --device 0 --type hdd --medium <the .vdi>`, then `VBoxManage closemedium disk <uuid>
  --delete` for the dead one. Check `showvminfo --machinereadable | Select-String IDE` first.
- **Windows 2000's GUI setup can loop forever** even with a perfect disk: after "Installing
  Components" it returns to "Installing Devices" and "Regional Settings" instead of "Completing the
  Windows 2000 Setup Wizard". `boot.ini` is already final and `setuperr.log` only has certificate
  noise, so the file copy is fine -- it is setup that never marks itself done. Do not burn hours on
  it; use the Windows XP guest (D14).
- **`VBoxManage keyboardputscancode` wants bytes as separate arguments.** `2a 18` (Shift + G) must be
  two argv entries; `"2a18"` and `"2a 18"` both fail with "is not a hex byte!". A make/break pair for
  one key (`1c` then `9c`) must be two calls, or the guest ignores it. Extended keys are two bytes in
  one call (`e0 50` = Down).
- **`keyboardputstring` types faster than a Win32 masked edit accepts.** The Windows product key
  arrived as `F6PGG - 4YYD - J3FF - 3T-R3 - 28P-3`. Type character by character with ~150-600 ms
  between keys (`docs/psp/vm-tools/vm-keys.ps1 -Text`) for anything a user would type by hand.
- **Do not rely on menu mnemonics in the guest.** PSP 7 does not paint its menu underlines here, so
  `Alt+<letter>` is a guess that silently does nothing. `F10` activates the menu bar, then
  Right/Down navigate deterministically.
- **Long key sequences drop keystrokes.** A 20-key sequence lost one press and landed on the wrong
  menu item. Verify every capture (the flyout makes the region white -- decode the PNG and measure)
  and retry with slower timing; that is what `docs/psp/vm-tools/capture-flyout.ps1` does.
- **A modal dialog that never takes focus looks frozen.** PSP 7's Tip of the Day ignored
  Space/Enter/Escape and Alt+Tab because the *main* window held focus. Opening the File menu
  dismisses it.
- **Smart App Control** is the single biggest Windows landmine: it silently blocks every unsigned
  binary, including cargo build scripts, and there are no exclusions. Check it first on any fresh
  Windows machine.
- **Tailscale can be "Running" but not connected.** `tailscale status` said "starting"; `tailscale
  up` brought the tailnet back and `gabriel-server` resolved again. `ssh gabriel-server` fails
  until then.
- **The vault note existed only on the server.** The desktop vault had no `Paintshop-RS.md`; it
  was copied over scp. If the vault and the server disagree, the project dir on the server is the
  older copy -- the desktop is now ahead.
- **Upstream is early alpha and moves daily.** Never build against `main` without pinning; the
  pinned `craft-libs` git revisions in `Cargo.toml` matter as much as the photocraft commit.
- **`cargo test --workspace` is red on this desktop, by design of one test.** See next action 3a:
  `photocraft-gpu`'s batched-timing test assumes CPU encode + GPU time == waited wall clock, which
  stops holding when eviction readbacks dominate on a fast GPU. Do not treat that failure as a
  signal about our changes; watch the other 4,798 tests.
- **Never move a `target/` directory to a new repo root.** Cargo's fingerprints survive the move,
  but build scripts already compiled under the old path bake in `env!("CARGO_MANIFEST_DIR")`. The
  re-root failed with `deflating the bundled fonts in .../vendor/photocraft/crates/text/../../assets/fonts:
  The system cannot find the path specified. (os error 3)` because `photocraft-text`'s build script
  still pointed at the deleted clone. `cargo clean` and a full rebuild is the fix; moving the cache
  saved nothing.
- **`cargo check` still needs the linker** (build scripts are executables). "No linker" does not
  look like a linker error on Windows; it looks like os error 4551 under SAC.
- **The Corel PSP specs are copyrighted.** Keep them in `docs/psp/reference/` (gitignored), cite
  facts, never copy text into shipped docs.
- **Windows 2000 in VirtualBox needs 1 CPU and the IOAPIC on.** Two CPUs give
  `STOP: c0000249` (`STATUS_IMAGE_MP_UP_MISMATCH`, UP kernel on a multiprocessor machine) and an
  off IOAPIC hangs the ACPI HAL at the "Starting Windows..." splash. Details and diagnosis in
  `docs/psp/vm-plan.md` section 11 -- do not "tune" those two values without re-testing.
- **`VBoxManage controlvm keyboardputscancode` takes one scancode group per call.** Passing
  `1c 9c` (Enter make+break) in a single invocation is silently ignored; call it twice.
- **Read guest files with 7-Zip, not `Mount-DiskImage`.** `7z l <disk>.vdi` walks the NTFS inside the
  VDI with no elevation; `Mount-DiskImage` on a VHD fails in a normal shell ("A required privilege is
  not held by the client").
- **In NTLDR's F8 menu, count the arrows and screenshot before Enter.** From *Safe Mode*, "Enable
  Boot Logging" is 3 downs and "Enable VGA Mode" is 4; guessing 4 silently boots the wrong mode.

## 6. Open questions for Gabriel

1. ~~**Public name.**~~ **Resolved 2026-10-21: Oil & Colour** (`oil-and-colour`). The Victorian
   trade term for the pigment-and-oils shop; free on GitHub, crates.io, npm and PyPI at check time;
   no overlap with Corel marks or the Craft suite. Registrar check and trademark search still owed
   before launch. See `docs/psp/VISION.md` -> "Chosen name" and D6.

2. ~~**GitHub / repo hosting.**~~ **Resolved:** private repo
   <https://github.com/gabriel-rivero/oil-and-colour>, created 2026-10-21 and pushed from this
   directory. Auth uses the stored `git` credential for `gabriel-rivero` (token scopes `repo` +
   `workflow`). The fork is re-rooted, so the repo is now the fork itself.
3. **Target hardware floor.** "Runs on a 2015 laptop with Intel HD" vs "modern integrated GPU"?
   This sets the performance budget and the GPU fallback work.
4. **Corpus sourcing.** Partly answered: the twelve samples Jasc shipped are extracted and are ours
   to read locally (not to redistribute), and the offline VDI method means no guest password is
   needed. Still open: whether to regenerate the full matrix in the guest (16-bit, greyscale,
   palette, masks, alpha, selections, text, tubes) and whether to ask the community for donated
   files with written permission.
5. **Scope of "nearly identical".** Do we reproduce PSP's 256-colour toolbar artwork era look, or
   a modern flat take on the same layout? (Recommendation: same layout and behaviour, modern
   rendering, our own icons.)
6. **Time budget.** Part-time solo (roadmap estimates assume ~20 h/week), or is this meant to be
   an agent-driven sprint?
7. **The `Windows XP` guest's password.** The account is `Windows XP VBOX`; `guestcontrol` rejects
   every password tried, so scripted runs and direct file copy are unavailable and the UI is driven
   by scancodes and screenshots. **No longer blocks the corpus:** the VDI can be read offline with
   7-Zip while the VM is off (done 2026-10-30). A password would still be the cheapest way to
   script dialog capture and copy files without powering the guest down.

## 7. File map

```
paintshop-rs/                the fork root: PhotoCraft @ 38bc5e91 + our additions
  README.md                 our project overview + quick start (root stays ours)
  AGENTS.md, ROADMAP.md,    upstream's, inherited as-is
  Cargo.toml, crates/, apps/, xtask/, docs/*   upstream's, untouched where possible
  .gitignore                upstream's rules + our marked additions
  baseline/                 pre-fork visual baseline screenshots (2026-10-21)
  crates/psp-format/        the .psp container reader (signature, header, block walker)
  docs/psp/                 everything we own
    VISION.md               why, who, what "nearly identical" means, naming/IP
    HANDOVER.md             this file
    landscape.md            market + prior art + format ecosystem
    psp-features.md         feature inventory, status tags, priorities
    psp9-menu-paths.md      candidate paths from the PSP 9 PDF (seed only, non-authoritative)
    menu-tree.psp7.md       the observed PSP 7.04 menu tree (from the VM captures)
    psp7-ui-index.md        what each capture under reference/psp7-ui/ shows
    vm-plan.md              PSP 7 reference VM: routes, capture protocol, the XP guest
    vm-setup.ps1            creates/extends the Windows 2000 VM (superseded, kept for the record)
    vm-tools/               host-side guest drivers: vm-keys.ps1, capture-flyout.ps1
    vm-images.md            install-media manifest: name/size/sha256
    architecture.md         fork architecture, new crates, rebase, budgets
    roadmap.md              M0-M8, exit criteria, immediate backlog
    decisions.md            ADRs D1-D14
    investigation.md        original server research log (historical)
    dependencies.md         what was installed on each machine, how to remove it
    reference/              copyrighted PDFs + VM images + captures (gitignored) + README
    upstream-readme.md      upstream's README, frozen for reference
```

Future additions stay namespaced: `crates/psp-*`, `psp/`, `docs/psp/`.
