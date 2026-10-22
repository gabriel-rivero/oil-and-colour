# Handover

Last updated: **2026-10-22** (after the UEFI/SVM reboot; same session as the SAC reboot's work).
Read this first, then `docs/psp/VISION.md`, then `docs/psp/roadmap.md` section "Immediate backlog".

## 1. Where the work stands

Phase: end of investigation, start of the fork. **No PSP-specific code has been written yet.**
Everything is documentation plus staged tooling.

Decided (see `docs/psp/decisions.md`):

- Fork **PhotoCraft** (Apache-2.0) rather than build from scratch (D1).
- Behaviour spec is **PSP 7.04**, PSP 9 manual as tie-breaker (D2).
- Our licence: **Apache-2.0** (D3).
- Base pinned at **`38bc5e91`** (2026-10-21) (D4).
- Public name **Oil & Colour** (slug `oil-and-colour`); internal `paintshop-rs` (D6).
- Every menu item is an **engine command** (D7).
- **Browser + Workspaces before effects** (D8).
- Read PSP formats broadly, write PSP 7-compatible narrowly (D11).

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
| Virtualization | **SVM on**, VBS off. VirtualBox 7.2.22 runs accelerated guests (verified 2026-10-22). **VM `psp7-win2000` exists** on `D:\vm\psp7-win2000\` with Windows 2000 mid-install (GUI wizard reached, powered off for the night): resume per `docs/psp/vm-plan.md` section 11.4 |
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
  and the IOAPIC (2026-10-22): text mode and the file copy complete; the GUI wizard is unfinished.
- The PSP format has public specs v3-v8; v5, v6, v7, v8 PDFs are on disk.
- No Rust crate exists for the PSP image format (crates.io, 2026-10-21).
- PSP 2023 is the last release, Windows-only, dormant per Corel support (Mar 2025).

Assumed / not yet verified:

- That our planned `.psp` writer output opens in real PSP 7 (needs a VM).
- Any performance number on this hardware.
- The exact PSP 7 menu tree (extraction from the PSP 9 PDF is still TODO).

## 4. Next actions, in order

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
   5c. Then capture pass 1 (menu bar and every top-level menu) with
      `VBoxManage controlvm psp7-win2000 screenshotpng` -- see `vm-plan.md` section 6.0; screenshots
      come from the host, no Guest Additions needed. Transcribe as you go into
      `docs/psp/menu-tree.psp7.md`; that file, not the PDF seed, is what `psp_menu_catalog.rs` gets
      generated from.
6. Create `crates/psp-format` skeleton: signature/header parsing, block walker, tests from the
   spec, register in `xtask/src/layers.rs` as L0.
7. Start corpus collection: post in the PSP community for donated `.psp` files with written
   permission; meanwhile generate fixtures from the spec.
8. Set up CI on the fork (check, layers, tests, wasm, snapshot) once a remote exists.

## 5. Gotchas learned the hard way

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
4. **Corpus sourcing.** Are you comfortable asking the PSP community for donated files, or do we
   generate everything in a VM from the archive.org PSP 7 ISO?
5. **Scope of "nearly identical".** Do we reproduce PSP's 256-colour toolbar artwork era look, or
   a modern flat take on the same layout? (Recommendation: same layout and behaviour, modern
   rendering, our own icons.)
6. **Time budget.** Part-time solo (roadmap estimates assume ~20 h/week), or is this meant to be
   an agent-driven sprint?

## 7. File map

```
paintshop-rs/                the fork root: PhotoCraft @ 38bc5e91 + our additions
  README.md                 our project overview + quick start (root stays ours)
  AGENTS.md, ROADMAP.md,    upstream's, inherited as-is
  Cargo.toml, crates/, apps/, xtask/, docs/*   upstream's, untouched where possible
  .gitignore                upstream's rules + our marked additions
  baseline/                 pre-fork visual baseline screenshots (2026-10-21)
  docs/psp/                 everything we own
    VISION.md               why, who, what "nearly identical" means, naming/IP
    HANDOVER.md             this file
    landscape.md            market + prior art + format ecosystem
    psp-features.md         feature inventory, status tags, priorities
    psp9-menu-paths.md      candidate paths from the PSP 9 PDF (seed only, non-authoritative)
    vm-plan.md              PSP 7 reference VM: routes, capture protocol, legal rules
    vm-setup.ps1            creates/extends the VM (idempotent; encodes the validated settings)
    vm-images.md            install-media manifest: name/size/sha256 of the guest + PSP ISOs
    architecture.md         fork architecture, new crates, rebase, budgets
    roadmap.md              M0-M8, exit criteria, immediate backlog
    decisions.md            ADRs D1-D12
    investigation.md        original server research log (historical)
    dependencies.md         what was installed on each machine, how to remove it
    reference/              copyrighted PDFs (gitignored) + README
    upstream-readme.md      upstream's README, frozen for reference
```

Future additions stay namespaced: `crates/psp-*`, `psp/`, `docs/psp/`.
